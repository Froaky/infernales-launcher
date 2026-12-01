//! Use case: install an instance, or install what it lacks and start its game.

use std::future::Future;

use launcher_domain::account::OfflineAccount;
use launcher_domain::install::layout::{self, UnsafeName};
use launcher_domain::instance::{Instance, InstanceId, Loader};
use launcher_domain::launch::{GameFolders, HostPath, LaunchCommand, LaunchSettings};
use launcher_domain::log_redaction::Redactor;
use launcher_domain::version::details::ResolvedVersion;
use launcher_domain::version::rules::Environment;

use super::file_installer::Verification;
use super::install_version::InstallTarget;
use super::instances::RecordPlayed;
use super::launch_game::{LaunchGame, LaunchGameError, LaunchTarget};
use super::resolve_version::{ResolveError, ResolveVersion};
use super::start_game::{RunningGame, start_game};
use crate::accounts::offline_account;
use crate::cancellation::CancellationToken;
use crate::game_log_file::GameLogFile;
use crate::ports::{
    AccountStore, AccountStoreError, AssetIndexSource, Downloader, FileCopier, GameLauncher,
    GameLogStore, InstalledFiles, InstanceRepository, InstanceStoreError, JavaRuntimeSource,
    Md5Hasher, NativesExtractor, ProcessError, ProgressSink, RuntimeFiles, Stage, VersionSource,
    WallClock,
};

/// Getting a version ready to run: what [`LaunchGame`] does, seen by [`PlayInstance`].
pub trait GamePreparation: Sync {
    /// Installs what the version needs, without an account.
    fn install_files(
        &self,
        target: InstallTarget<'_>,
        progress: &impl ProgressSink,
        cancel: &CancellationToken,
    ) -> impl Future<Output = Result<(), LaunchGameError>> + Send;

    /// Installs what is missing and returns the command that starts the game.
    fn prepare(
        &self,
        target: LaunchTarget<'_>,
        progress: &impl ProgressSink,
        cancel: &CancellationToken,
    ) -> impl Future<Output = Result<LaunchCommand, LaunchGameError>> + Send;
}

impl<D, A, F, S, R, N, C> GamePreparation for LaunchGame<D, A, F, S, R, N, C>
where
    D: Downloader,
    A: AssetIndexSource,
    F: InstalledFiles,
    S: JavaRuntimeSource,
    R: RuntimeFiles,
    N: NativesExtractor,
    C: FileCopier,
    Self: Sync,
{
    fn install_files(
        &self,
        target: InstallTarget<'_>,
        progress: &impl ProgressSink,
        cancel: &CancellationToken,
    ) -> impl Future<Output = Result<(), LaunchGameError>> + Send {
        LaunchGame::install_files(self, target, progress, cancel)
    }

    fn prepare(
        &self,
        target: LaunchTarget<'_>,
        progress: &impl ProgressSink,
        cancel: &CancellationToken,
    ) -> impl Future<Output = Result<LaunchCommand, LaunchGameError>> + Send {
        LaunchGame::prepare(self, target, progress, cancel)
    }
}

/// Where this launcher runs: fixed for the whole program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Host {
    /// The data folder, as the system names it.
    pub data: HostPath,
    /// The system the game runs on.
    pub environment: Environment,
    /// Version of this launcher, which the game receives.
    pub launcher_version: String,
    /// The folder of the player's user, hidden from the log files of the game. Unknown when
    /// the system does not say.
    pub home: Option<String>,
}

/// The adapters [`PlayInstance`] needs besides the preparation and the process.
pub struct PlayPorts<R, V, S, H, W, L> {
    /// Where instances are kept.
    pub instances: R,
    /// Where version files come from.
    pub versions: V,
    /// Where the chosen account is kept.
    pub accounts: S,
    /// Derives offline UUIDs.
    pub hasher: H,
    /// Dates the last play and names its log file.
    pub clock: W,
    /// Where the log of each play is written.
    pub logs: L,
}

/// Installs an instance, or installs what it lacks and starts its game.
pub struct PlayInstance<R, V, S, H, W, L, P, G> {
    ports: PlayPorts<R, V, S, H, W, L>,
    preparation: P,
    launcher: G,
    host: Host,
}

impl<R, V, S, H, W, L, P, G> PlayInstance<R, V, S, H, W, L, P, G>
where
    R: InstanceRepository,
    V: VersionSource,
    S: AccountStore,
    H: Md5Hasher,
    W: WallClock,
    L: GameLogStore,
    P: GamePreparation,
    G: GameLauncher,
{
    /// The use case over `ports`, preparing with `preparation`, starting with `launcher`, on
    /// `host`.
    #[must_use]
    pub fn new(
        ports: PlayPorts<R, V, S, H, W, L>,
        preparation: P,
        launcher: G,
        host: Host,
    ) -> Self {
        Self {
            ports,
            preparation,
            launcher,
            host,
        }
    }

    /// Installs everything the instance `id` needs to be played: version, Java and natives.
    ///
    /// # Errors
    /// Returns [`PlayError::Cancelled`] when `cancel` stops it, or the first failure.
    pub async fn install(
        &self,
        id: &InstanceId,
        progress: &impl ProgressSink,
        cancel: &CancellationToken,
    ) -> Result<(), PlayError> {
        let reporting = Reporting { progress, cancel };
        self.install_checking(id, Verification::Quick, reporting)
            .await
    }

    /// Checks the hash of every file the instance needs, the Java runtime included, and
    /// downloads again whatever is missing or damaged. It never touches the game folder:
    /// worlds, options and mods stay as they are. Like [`PlayInstance::install`], it needs
    /// no account and starts no process.
    ///
    /// # Errors
    /// The same as [`PlayInstance::install`].
    pub async fn repair(
        &self,
        id: &InstanceId,
        progress: &impl ProgressSink,
        cancel: &CancellationToken,
    ) -> Result<(), PlayError> {
        let reporting = Reporting { progress, cancel };
        self.install_checking(id, Verification::Full, reporting)
            .await
    }

    async fn install_checking(
        &self,
        id: &InstanceId,
        verification: Verification,
        reporting: Reporting<'_, impl ProgressSink>,
    ) -> Result<(), PlayError> {
        let Reporting { progress, cancel } = reporting;
        let instance = self.ports.instances.get(id)?;
        let version = self.resolve(&instance).await?;
        let target = InstallTarget {
            version: &version,
            environment: &self.host.environment,
            verification,
        };
        let installed = self
            .preparation
            .install_files(target, progress, cancel)
            .await;
        installed.map_err(|error| launch_failure(error, cancel))
    }

    /// Installs what the instance `id` lacks and starts its game. Announces
    /// [`Stage::Starting`] right before creating the process, and records the play once the
    /// process exists.
    ///
    /// # Errors
    /// Returns [`PlayError::AccountMissing`] before anything else when no account was
    /// chosen, [`PlayError::Cancelled`] when `cancel` stops it before the process exists, or
    /// the first failure.
    pub async fn play(
        &self,
        id: &InstanceId,
        progress: &impl ProgressSink,
        cancel: &CancellationToken,
    ) -> Result<RunningGame<G::Process>, PlayError> {
        let instance = self.ports.instances.get(id)?;
        let account = self.account()?;
        let version = self.resolve(&instance).await?;
        let launchable = Launchable {
            instance: &instance,
            version: &version,
            account: &account,
        };
        let command = self.prepare(launchable, progress, cancel).await?;
        if cancel.is_cancelled() {
            return Err(PlayError::Cancelled);
        }
        progress.stage(Stage::Starting);
        let game = start_game(&self.launcher, &command)?;
        let game = match self.open_log_file(&instance, &account) {
            Some(file) => game.with_log_file(file),
            None => game,
        };
        // The game already runs: failing to date the play must not stop it, and the next
        // play records it again.
        let _ = RecordPlayed::new(&self.ports.instances, &self.ports.clock).execute(id);
        Ok(game)
    }

    /// The log file of this play. Without one the game still plays: a log is never worth
    /// stopping a game for.
    fn open_log_file(&self, instance: &Instance, account: &OfflineAccount) -> Option<GameLogFile> {
        let writer = self
            .ports
            .logs
            .create(&instance.id, self.ports.clock.now())
            .ok()?;
        let redactor = Redactor::new(
            vec![account.access_token().to_owned()],
            self.host.home.as_deref(),
            self.host.data.as_str(),
        );
        let mut file = GameLogFile::new(writer, redactor);
        let loader = match &instance.loader {
            Loader::Vanilla => String::new(),
            Loader::Fabric { loader_version } => {
                format!(" with Fabric Loader {loader_version}")
            }
        };
        file.note(&format!(
            "Infernales {} - Minecraft {}{loader}",
            self.host.launcher_version, instance.version
        ));
        file.note(&format!(
            "Memory {} MB, extra JVM arguments: {}",
            instance.memory.maximum_mb(),
            instance.jvm_arguments.as_slice().join(" ")
        ));
        Some(file)
    }

    fn account(&self) -> Result<OfflineAccount, PlayError> {
        let name = self
            .ports
            .accounts
            .load()?
            .ok_or(PlayError::AccountMissing)?;
        Ok(offline_account(name, &self.ports.hasher))
    }

    async fn resolve(&self, instance: &Instance) -> Result<ResolvedVersion, PlayError> {
        Ok(ResolveVersion::new(&self.ports.versions)
            .execute(&instance.launch_version())
            .await?)
    }

    async fn prepare(
        &self,
        launchable: Launchable<'_>,
        progress: &impl ProgressSink,
        cancel: &CancellationToken,
    ) -> Result<LaunchCommand, PlayError> {
        let Launchable {
            instance,
            version,
            account,
        } = launchable;
        let folders = GameFolders {
            data: self.host.data.clone(),
            game: self
                .host
                .data
                .join(&layout::instance_game(instance.id.as_str())?),
        };
        let settings = LaunchSettings {
            memory: instance.memory,
            jvm_arguments: instance.jvm_arguments.clone(),
            display: instance.display,
            launcher_version: self.host.launcher_version.clone(),
        };
        let target = LaunchTarget {
            version,
            environment: &self.host.environment,
            account,
            folders: &folders,
            settings: &settings,
            verification: Verification::Quick,
        };
        let prepared = self.preparation.prepare(target, progress, cancel).await;
        prepared.map_err(|error| launch_failure(error, cancel))
    }
}

/// What is launched, for whom.
/// Where a long step reports its progress and where it learns it was cancelled.
struct Reporting<'a, P> {
    progress: &'a P,
    cancel: &'a CancellationToken,
}

#[derive(Clone, Copy)]
struct Launchable<'a> {
    instance: &'a Instance,
    version: &'a ResolvedVersion,
    account: &'a OfflineAccount,
}

/// A failure while the token is cancelled is the cancellation itself, whatever step noticed.
fn launch_failure(error: LaunchGameError, cancel: &CancellationToken) -> PlayError {
    if cancel.is_cancelled() {
        PlayError::Cancelled
    } else {
        PlayError::Launch(error)
    }
}

/// Why an instance could not be installed or started.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PlayError {
    /// The instance cannot be read.
    #[error(transparent)]
    Instance(#[from] InstanceStoreError),
    /// No account was chosen yet.
    #[error("no account was chosen")]
    AccountMissing,
    /// The chosen account cannot be read.
    #[error(transparent)]
    Account(#[from] AccountStoreError),
    /// The version cannot be resolved.
    #[error(transparent)]
    Version(#[from] ResolveError),
    /// The game folder cannot be named.
    #[error(transparent)]
    UnsafeName(#[from] UnsafeName),
    /// Installing or preparing failed.
    #[error(transparent)]
    Launch(LaunchGameError),
    /// The process could not be started.
    #[error(transparent)]
    Process(#[from] ProcessError),
    /// The operation was cancelled.
    #[error("the operation was cancelled")]
    Cancelled,
}

#[cfg(test)]
#[path = "play_instance_tests.rs"]
mod tests;
