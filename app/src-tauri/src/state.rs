//! The state Tauri manages: the use cases built once with the real adapters, and the games
//! that are running. Nothing else is global.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use launcher_app::activity::InstanceActivity;
use launcher_app::game_log::SharedGameLog;
use launcher_app::loader_profiles::LoaderProfiles;
use launcher_app::retry::{RetryPolicy, RetryingDownloader};
use launcher_app::usecases::{
    DetectHardware, GetMod, GetModIcon, Host, IconAddresses, InstallMods, LaunchGame, LaunchPorts,
    ListInstanceMods, ModPorts, PlanModRemoval, PlanMods, PlayInstance, PlayPorts, RemoveMods,
    SearchMods, TuningPorts,
};
use launcher_domain::instance::InstanceId;
use launcher_domain::launch::HostPath;
use launcher_domain::network::AllowedHosts;
use launcher_domain::version::rules::{Arch, Environment, OsName};
use launcher_infra::account_store::JsonAccountStore;
use launcher_infra::app_paths::{AppPaths, home_folder};
use launcher_infra::download::HttpDownloader;
use launcher_infra::files::LocalFiles;
use launcher_infra::folder_opener::SystemFolderOpener;
use launcher_infra::game_folder_copier::LocalGameFolderCopier;
use launcher_infra::game_logs::FileGameLogStore;
use launcher_infra::game_options::FileGameOptionsStore;
use launcher_infra::hardware_probe::OsHardwareProbe;
use launcher_infra::hardware_store::JsonHardwareCorrectionStore;
use launcher_infra::hash::{RustCryptoMd5, RustCryptoSha1};
use launcher_infra::http::client_for;
use launcher_infra::instance_store::JsonInstanceRepository;
use launcher_infra::loaders::FabricInstaller;
use launcher_infra::mod_files::LocalModFiles;
use launcher_infra::mod_icons::DiskModIcons;
use launcher_infra::modrinth::ModrinthSource;
use launcher_infra::mods_store::JsonModsStore;
use launcher_infra::mojang::{
    MojangAssetIndexSource, MojangJavaRuntimeSource, MojangVersionSource,
};
use launcher_infra::natives::ZipNativesExtractor;
use launcher_infra::process::TokioGameLauncher;
use launcher_infra::recipes::EmbeddedRecipes;
use launcher_infra::settings_store::JsonSettingsStore;
use launcher_infra::system_locale::OsSystemLocale;
use launcher_infra::system_memory::OsSystemMemory;
use launcher_infra::time::{RandomInstanceIds, SystemClock, SystemWallClock, TokioSleeper};
use launcher_infra::transport::ReqwestTransport;
use launcher_infra::tuning_backups::FileTuningBackups;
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

/// The Fabric metadata service with the real transport.
pub type RealLoaders = FabricInstaller<ReqwestTransport>;

/// Version files: Mojang's, and the profiles of the mod loaders.
pub type RealVersions =
    LoaderProfiles<RealLoaders, MojangVersionSource<RustCryptoSha1, ReqwestTransport>>;

/// Installing and playing instances with the real adapters.
pub type RealPlay = PlayInstance<
    JsonInstanceRepository,
    RealVersions,
    JsonAccountStore,
    RustCryptoMd5,
    SystemWallClock,
    FileGameLogStore,
    RealLaunch,
    TokioGameLauncher,
>;

/// Downloads files with retries: the mods an install brings.
pub type RealModDownloader = RetryingDownloader<HttpDownloader<ReqwestTransport>, TokioSleeper>;

/// Plans what a request would install, with the real adapters.
pub type RealModPlanner<'a> = PlanMods<
    &'a JsonInstanceRepository,
    &'a ModrinthSource,
    &'a JsonModsStore,
    &'a LocalModFiles,
    &'a EmbeddedRecipes,
>;

/// Installs the plan of a request, with the real adapters.
pub type RealModInstaller<'a> = InstallMods<
    &'a JsonInstanceRepository,
    &'a ModrinthSource,
    &'a JsonModsStore,
    &'a LocalModFiles,
    &'a EmbeddedRecipes,
    &'a RealModDownloader,
>;

/// The ports "My PC" needs, all borrowed from the state.
pub type RealTuningPorts<'a> = TuningPorts<
    &'a JsonInstanceRepository,
    &'a FileGameOptionsStore,
    &'a FileTuningBackups,
    &'a OsHardwareProbe,
    &'a OsSystemMemory,
    &'a JsonHardwareCorrectionStore,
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
    /// The service of the mod loaders, asked on demand.
    pub loaders: RealLoaders,
    /// Installs and plays; shared with the tasks that run operations.
    pub play: Arc<RealPlay>,
    /// Where mods come from: Modrinth. Asked only when the player does something.
    pub mod_source: ModrinthSource,
    /// What Infernales installed in each instance.
    pub mods_store: JsonModsStore,
    /// The `mods` folder of each instance.
    pub mod_files: LocalModFiles,
    /// The recipes that ship with the launcher.
    pub recipes: EmbeddedRecipes,
    /// Icons of mods, downloaded on request and kept on disk.
    pub mod_icons: DiskModIcons,
    /// The icon addresses the core has seen, so an icon costs no request to the source.
    pub icon_addresses: IconAddresses,
    /// Downloads the mods of an install.
    pub mod_downloader: RealModDownloader,
    /// The adapters of "My PC".
    pub tuning: TuningAdapters,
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
        let ports = play_ports(data, &transport, &allowed);
        let loaders = FabricInstaller::with_transport(transport.clone(), allowed.clone());
        let mods = ModAdapters::new(data, &transport, &allowed);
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
            loaders,
            play: Arc::new(PlayInstance::new(ports, launch, TokioGameLauncher, host)),
            mod_source: mods.source,
            mods_store: JsonModsStore::new(data),
            mod_files: LocalModFiles::new(data),
            recipes: EmbeddedRecipes::load()?,
            mod_icons: mods.icons,
            icon_addresses: IconAddresses::new(),
            mod_downloader: mods.downloader,
            tuning: TuningAdapters::new(data),
            activity: InstanceActivity::new(),
            games: Games::default(),
        })
    }
}

impl AppState {
    /// The ports the mod use cases share, all borrowed from this state.
    fn mod_ports(
        &self,
    ) -> ModPorts<
        &JsonInstanceRepository,
        &ModrinthSource,
        &JsonModsStore,
        &LocalModFiles,
        &EmbeddedRecipes,
    > {
        ModPorts {
            instances: &self.instances,
            source: &self.mod_source,
            store: &self.mods_store,
            files: &self.mod_files,
            recipes: &self.recipes,
        }
    }

    /// Detects the computer, with the corrections of the player.
    pub fn detect_hardware(
        &self,
    ) -> DetectHardware<&OsHardwareProbe, &OsSystemMemory, &JsonHardwareCorrectionStore> {
        DetectHardware::new(&self.tuning.probe, &self.memory, &self.tuning.corrections)
    }

    /// The ports of the recommended configuration, applying it and undoing it.
    pub fn tuning_ports(&self) -> RealTuningPorts<'_> {
        TuningPorts {
            instances: &self.instances,
            options: &self.tuning.options,
            backups: &self.tuning.backups,
            hardware: self.detect_hardware(),
        }
    }

    /// Plans what a request would install.
    pub fn mods_planner(&self) -> RealModPlanner<'_> {
        PlanMods::new(self.mod_ports(), self.icon_addresses.clone())
    }

    /// Carries out a request.
    pub fn mods_installer(&self) -> RealModInstaller<'_> {
        InstallMods::new(self.mods_planner(), &self.mod_downloader)
    }

    /// Searches for mods for an instance.
    pub fn search_mods(
        &self,
    ) -> SearchMods<&JsonInstanceRepository, &ModrinthSource, &JsonModsStore> {
        SearchMods::new(
            &self.instances,
            &self.mod_source,
            &self.mods_store,
            self.icon_addresses.clone(),
        )
    }

    /// Reads the details of one mod for an instance.
    pub fn get_mod(&self) -> GetMod<&JsonInstanceRepository, &ModrinthSource, &JsonModsStore> {
        GetMod::new(
            &self.instances,
            &self.mod_source,
            &self.mods_store,
            self.icon_addresses.clone(),
        )
    }

    /// Lists the mods of an instance.
    pub fn list_mods(
        &self,
    ) -> ListInstanceMods<&JsonInstanceRepository, &JsonModsStore, &LocalModFiles> {
        ListInstanceMods::new(&self.instances, &self.mods_store, &self.mod_files)
    }

    /// Plans a removal.
    pub fn plan_removal(&self) -> PlanModRemoval<&JsonInstanceRepository, &JsonModsStore> {
        PlanModRemoval::new(&self.instances, &self.mods_store)
    }

    /// Removes mods.
    pub fn remove_mods(
        &self,
    ) -> RemoveMods<&JsonInstanceRepository, &JsonModsStore, &LocalModFiles> {
        RemoveMods::new(
            &self.instances,
            &self.mods_store,
            &self.mod_files,
            self.activity.clone(),
        )
    }

    /// The recipes, in the order they are shown.
    pub fn recipes_catalog(&self) -> &[launcher_domain::mods::recipe::Recipe] {
        launcher_app::ports::RecipeCatalog::recipes(&self.recipes)
    }

    /// Reads an instance, to fail fast on one that does not exist.
    pub fn instances_get(
        &self,
        id: &InstanceId,
    ) -> Result<launcher_domain::instance::Instance, launcher_app::ports::InstanceStoreError> {
        launcher_app::ports::InstanceRepository::get(&self.instances, id)
    }

    /// Gives the icon of a mod.
    pub fn mod_icon(&self) -> GetModIcon<&ModrinthSource, &DiskModIcons> {
        GetModIcon::new(
            &self.mod_source,
            &self.mod_icons,
            self.icon_addresses.clone(),
        )
    }
}

/// The adapters of "My PC". None of them uses the network.
pub struct TuningAdapters {
    /// Reads the computer when asked, and keeps the answer.
    pub probe: OsHardwareProbe,
    /// What the player corrected about the detected hardware.
    pub corrections: JsonHardwareCorrectionStore,
    /// The `options.txt` of each instance.
    pub options: FileGameOptionsStore,
    /// The copies taken before the configuration of an instance changes.
    pub backups: FileTuningBackups,
}

impl TuningAdapters {
    fn new(data: &Path) -> Self {
        Self {
            probe: OsHardwareProbe::new(),
            corrections: JsonHardwareCorrectionStore::new(data),
            options: FileGameOptionsStore::new(data),
            backups: FileTuningBackups::new(data),
        }
    }
}

/// The adapters that talk to the mod source: its API, its icons and its files.
struct ModAdapters {
    source: ModrinthSource,
    icons: DiskModIcons,
    downloader: RealModDownloader,
}

impl ModAdapters {
    fn new(data: &Path, transport: &ReqwestTransport, allowed: &AllowedHosts) -> Self {
        Self {
            source: ModrinthSource::with_parts(
                transport.clone(),
                allowed.clone(),
                TokioSleeper,
                SystemClock::new(),
            ),
            icons: DiskModIcons::with_transport(transport.clone(), allowed.clone(), data),
            downloader: RetryingDownloader::new(
                HttpDownloader::new(transport.clone(), allowed.clone(), data),
                TokioSleeper,
                RetryPolicy::default(),
            ),
        }
    }
}

/// The adapters of installing and playing: version files from Mojang and the loader profiles.
fn play_ports(
    data: &Path,
    transport: &ReqwestTransport,
    allowed: &AllowedHosts,
) -> PlayPorts<
    JsonInstanceRepository,
    RealVersions,
    JsonAccountStore,
    RustCryptoMd5,
    SystemWallClock,
    FileGameLogStore,
> {
    let mojang =
        MojangVersionSource::with_transport(transport.clone(), allowed.clone(), RustCryptoSha1);
    PlayPorts {
        instances: JsonInstanceRepository::new(data),
        versions: LoaderProfiles::new(
            FabricInstaller::with_transport(transport.clone(), allowed.clone()),
            mojang,
        ),
        accounts: JsonAccountStore::new(data),
        hasher: RustCryptoMd5,
        clock: SystemWallClock,
        logs: FileGameLogStore::new(data),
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
