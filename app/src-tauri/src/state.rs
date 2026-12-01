//! The state Tauri manages: the use cases built once with the real adapters, and the games
//! that are running. Nothing else is global.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use launcher_app::activity::InstanceActivity;
use launcher_app::game_log::SharedGameLog;
use launcher_app::retry::{RetryPolicy, RetryingDownloader};
use launcher_app::usecases::{Host, LaunchGame, LaunchPorts, PlayInstance, PlayPorts};
use launcher_domain::instance::InstanceId;
use launcher_domain::launch::HostPath;
use launcher_domain::network::AllowedHosts;
use launcher_domain::version::rules::{Arch, Environment, OsName};
use launcher_infra::account_store::JsonAccountStore;
use launcher_infra::app_paths::AppPaths;
use launcher_infra::download::HttpDownloader;
use launcher_infra::files::LocalFiles;
use launcher_infra::folder_opener::SystemFolderOpener;
use launcher_infra::game_folder_copier::LocalGameFolderCopier;
use launcher_infra::game_logs::FileGameLogStore;
use launcher_infra::hash::{RustCryptoMd5, RustCryptoSha1};
use launcher_infra::http::client_for;
use launcher_infra::instance_store::JsonInstanceRepository;
use launcher_infra::mojang::{
    MojangAssetIndexSource, MojangJavaRuntimeSource, MojangVersionSource,
};
use launcher_infra::natives::ZipNativesExtractor;
use launcher_infra::process::TokioGameLauncher;
use launcher_infra::settings_store::JsonSettingsStore;
use launcher_infra::system_locale::OsSystemLocale;
use launcher_infra::system_memory::OsSystemMemory;
use launcher_infra::time::{RandomInstanceIds, SystemWallClock, TokioSleeper};
use launcher_infra::transport::ReqwestTransport;
use tokio::sync::Notify;

/// Preparing a game with the real adapters.
pub type RealLaunch = LaunchGame<
    RetryingDownloader<HttpDownloader<ReqwestTransport>, TokioSleeper>,
    MojangAssetIndexSource<ReqwestTransport>,
    LocalFiles,
    MojangJavaRuntimeSource<ReqwestTransport>,
    LocalFiles,
    ZipNativesExtractor,
    LocalFiles,
>;

/// Installing and playing instances with the real adapters.
pub type RealPlay = PlayInstance<
    JsonInstanceRepository,
    MojangVersionSource<RustCryptoSha1, ReqwestTransport>,
    JsonAccountStore,
    RustCryptoMd5,
    SystemWallClock,
    FileGameLogStore,
    RealLaunch,
    TokioGameLauncher,
>;

/// Everything the commands need.
pub struct AppState {
    /// The instances of the data folder.
    pub instances: JsonInstanceRepository,
    /// The chosen account.
    pub accounts: JsonAccountStore,
    /// Where the settings of the launcher are kept.
    pub settings: JsonSettingsStore,
    /// The memory of the computer, read the first time it is needed.
    pub memory: OsSystemMemory,
    /// The language of the system, read the first time it is needed.
    pub locale: OsSystemLocale,
    /// Shows folders in the file manager.
    pub opener: SystemFolderOpener,
    /// Copies the game folder when an instance is duplicated.
    pub copier: LocalGameFolderCopier,
    /// Names new instances.
    pub ids: RandomInstanceIds,
    /// Installs and plays; shared with the tasks that run operations.
    pub play: Arc<RealPlay>,
    /// What each instance is doing.
    pub activity: InstanceActivity,
    /// The games started in this session.
    pub games: Games,
}

impl AppState {
    /// Builds every adapter on the data folder `data`.
    ///
    /// # Errors
    /// Fails when the HTTP client cannot be built or `data` is not valid Unicode.
    pub fn new(data: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let environment = current_environment();
        let host = Host {
            data: HostPath::new(
                data.to_str().ok_or("the data folder must be Unicode")?,
                &environment.os,
            ),
            environment,
            launcher_version: env!("CARGO_PKG_VERSION").to_owned(),
            home: home_folder(),
        };
        let allowed = AllowedHosts::official();
        let transport = ReqwestTransport::new(client_for(&allowed)?);
        let ports = PlayPorts {
            instances: JsonInstanceRepository::new(data),
            versions: MojangVersionSource::with_transport(
                transport.clone(),
                allowed.clone(),
                RustCryptoSha1,
            ),
            accounts: JsonAccountStore::new(data),
            hasher: RustCryptoMd5,
            clock: SystemWallClock,
            logs: FileGameLogStore::new(data),
        };
        let launch = real_launch(transport, allowed, data);
        Ok(Self {
            instances: JsonInstanceRepository::new(data),
            accounts: JsonAccountStore::new(data),
            settings: JsonSettingsStore::new(data),
            memory: OsSystemMemory::new(),
            locale: OsSystemLocale::new(),
            opener: SystemFolderOpener::new(data),
            copier: LocalGameFolderCopier::new(data),
            ids: RandomInstanceIds::new(),
            play: Arc::new(PlayInstance::new(ports, launch, TokioGameLauncher, host)),
            activity: InstanceActivity::new(),
            games: Games::default(),
        })
    }
}

/// The data folder: `INFERNALES_DATA_DIR` or the system's, made absolute because the game
/// runs in another folder.
///
/// # Errors
/// Fails when the data folder cannot be determined.
pub fn data_folder() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let paths = AppPaths::from_environment()?;
    Ok(std::path::absolute(paths.data_dir())?)
}

/// The folder of the user, hidden from the log files of the game. Unknown when the system does
/// not say.
fn home_folder() -> Option<String> {
    let variable = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    std::env::var(variable)
        .ok()
        .filter(|home| !home.trim().is_empty())
}

fn current_environment() -> Environment {
    Environment::new(
        OsName::from_rust_target(std::env::consts::OS),
        Arch::from_name(std::env::consts::ARCH),
    )
}

fn real_launch(transport: ReqwestTransport, allowed: AllowedHosts, root: &Path) -> RealLaunch {
    let downloader = RetryingDownloader::new(
        HttpDownloader::new(transport.clone(), allowed.clone(), root),
        TokioSleeper,
        RetryPolicy::default(),
    );
    LaunchGame::new(LaunchPorts {
        downloader,
        asset_indexes: MojangAssetIndexSource::new(transport.clone(), allowed.clone(), root),
        files: LocalFiles::new(root),
        runtimes: MojangJavaRuntimeSource::with_transport(transport, allowed),
        runtime_files: LocalFiles::new(root),
        natives: ZipNativesExtractor::new(root),
        copier: LocalFiles::new(root),
    })
}

/// A running game as the commands see it: a way to stop it.
#[derive(Debug, Clone, Default)]
pub struct GameControl {
    /// Wakes the task that follows the game, which then ends it.
    pub stop: Arc<Notify>,
}

/// The games of this session: how to stop the running ones, and the output of every one.
#[derive(Debug, Default)]
pub struct Games {
    running: Mutex<HashMap<InstanceId, GameControl>>,
    logs: Mutex<HashMap<InstanceId, SharedGameLog>>,
}

impl Games {
    /// Registers the game of `instance`, which keeps its output in `log`.
    pub fn started(&self, instance: &InstanceId, control: GameControl, log: SharedGameLog) {
        lock(&self.running).insert(instance.clone(), control);
        lock(&self.logs).insert(instance.clone(), log);
    }

    /// Forgets the control of a game that exited. Its output stays readable.
    pub fn exited(&self, instance: &InstanceId) {
        lock(&self.running).remove(instance);
    }

    /// The control of the running game of `instance`.
    pub fn control(&self, instance: &InstanceId) -> Option<GameControl> {
        lock(&self.running).get(instance).cloned()
    }

    /// The output of the last game of `instance` in this session.
    pub fn log(&self, instance: &InstanceId) -> Option<SharedGameLog> {
        lock(&self.logs).get(instance).cloned()
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    // A poisoned lock only means a holder panicked; the map itself is still consistent.
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
