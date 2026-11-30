//! Use case: get everything a version needs on disk and build the command that starts it.

use std::num::NonZeroUsize;

use launcher_domain::account::OfflineAccount;
use launcher_domain::install::assets::{AssetIndex, AssetLayout};
use launcher_domain::install::layout::{self, UnsafeName};
use launcher_domain::install::plan::InstallPlan;
use launcher_domain::launch::{
    GameFolders, LaunchCommand, LaunchError, LaunchRequest, LaunchSettings, build_launch_command,
    native_archives,
};
use launcher_domain::version::details::ResolvedVersion;
use launcher_domain::version::rules::Environment;

use super::file_installer::{DEFAULT_CONCURRENCY, InstallationPlan, Verification};
use super::install_runtime::{InstallRuntime, RuntimeInstallError, RuntimeTarget};
use super::install_version::{InstallError, InstallTarget, InstallVersion};
use crate::cancellation::CancellationToken;
use crate::ports::{
    AssetIndexError, AssetIndexSource, Downloader, FileCopier, InstalledFiles, JavaRuntimeSource,
    NativesError, NativesExtractor, ProgressSink, RuntimeFiles, Stage, StorageError,
};

/// The adapters a launch needs.
pub struct LaunchPorts<D, A, F, S, R, N, C> {
    /// Downloads verified files.
    pub downloader: D,
    /// Reads asset indexes.
    pub asset_indexes: A,
    /// Reads what is in the data folder.
    pub files: F,
    /// Lists Java runtimes and reads their manifests.
    pub runtimes: S,
    /// Creates the folders, permissions and links of a runtime.
    pub runtime_files: R,
    /// Unpacks native libraries.
    pub natives: N,
    /// Copies the assets of legacy versions by name.
    pub copier: C,
}

/// What to launch, for whom, where and how.
#[derive(Debug, Clone, Copy)]
pub struct LaunchTarget<'a> {
    /// The version, with its inheritance resolved.
    pub version: &'a ResolvedVersion,
    /// The system the game runs on.
    pub environment: &'a Environment,
    /// Who plays.
    pub account: &'a OfflineAccount,
    /// The data and game folders.
    pub folders: &'a GameFolders,
    /// The player's choices.
    pub settings: &'a LaunchSettings,
    /// How files already on disk are checked.
    pub verification: Verification,
}

/// What a launch would do, without doing it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchPreview {
    /// The files of the version: to download and already valid.
    pub version_files: InstallationPlan,
    /// The files of the Java runtime: to download and already valid.
    pub runtime_files: InstallationPlan,
    /// The command that would start the game.
    pub command: LaunchCommand,
}

/// Installs a version and its Java runtime, unpacks its natives, prepares its assets and
/// builds its launch command. Starting the process is [`super::start_game`].
pub struct LaunchGame<D, A, F, S, R, N, C> {
    ports: LaunchPorts<D, A, F, S, R, N, C>,
    concurrency: NonZeroUsize,
}

impl<D, A, F, S, R, N, C> LaunchGame<D, A, F, S, R, N, C>
where
    D: Downloader,
    A: AssetIndexSource,
    F: InstalledFiles,
    S: JavaRuntimeSource,
    R: RuntimeFiles,
    N: NativesExtractor,
    C: FileCopier,
{
    /// Creates the use case with [`DEFAULT_CONCURRENCY`].
    #[must_use]
    pub fn new(ports: LaunchPorts<D, A, F, S, R, N, C>) -> Self {
        Self {
            ports,
            concurrency: DEFAULT_CONCURRENCY,
        }
    }

    /// The same use case with at most `concurrency` downloads at once.
    #[must_use]
    pub fn with_concurrency(self, concurrency: NonZeroUsize) -> Self {
        Self {
            concurrency,
            ..self
        }
    }

    /// Plans the installation and builds the command. Writes nothing (it may read metadata
    /// into memory).
    ///
    /// # Errors
    /// Returns a [`LaunchGameError`] when something cannot be planned or the command cannot
    /// be built.
    pub async fn preview(
        &self,
        target: LaunchTarget<'_>,
    ) -> Result<LaunchPreview, LaunchGameError> {
        let index = self.asset_index(install_target(target)).await?;
        let command = build_command(target, index.as_ref())?;
        let version_files = self
            .version_installer()
            .plan(install_target(target))
            .await?;
        let runtime_files = self
            .runtime_installer()
            .plan(runtime_target(install_target(target)))
            .await?;
        Ok(LaunchPreview {
            version_files,
            runtime_files,
            command,
        })
    }

    /// Installs what is missing, unpacks the natives, prepares legacy assets and returns the
    /// command. The command is built first, so a version that cannot be launched fails
    /// before anything is downloaded. Announces each [`Stage`] on `progress`.
    ///
    /// # Errors
    /// Returns a [`LaunchGameError`] for the first step that fails.
    pub async fn prepare(
        &self,
        target: LaunchTarget<'_>,
        progress: &impl ProgressSink,
        cancel: &CancellationToken,
    ) -> Result<LaunchCommand, LaunchGameError> {
        let index = self.asset_index(install_target(target)).await?;
        let command = build_command(target, index.as_ref())?;
        self.download(install_target(target), progress, cancel)
            .await?;
        progress.stage(Stage::ExtractingNatives);
        self.unpack(install_target(target), index.as_ref()).await?;
        Ok(command)
    }

    /// Installs what a version needs to be launched, without an account or a game folder:
    /// its files, its Java runtime, its natives and its legacy assets. Announces each
    /// [`Stage`] on `progress`.
    ///
    /// # Errors
    /// Returns a [`LaunchGameError`] for the first step that fails; versions that cannot be
    /// launched fail before anything is downloaded.
    pub async fn install_files(
        &self,
        target: InstallTarget<'_>,
        progress: &impl ProgressSink,
        cancel: &CancellationToken,
    ) -> Result<(), LaunchGameError> {
        let index = self.asset_index(target).await?;
        if index.as_ref().map(|index| index.layout) == Some(AssetLayout::MapToResources) {
            return Err(LaunchError::UnsupportedAssets.into());
        }
        self.download(target, progress, cancel).await?;
        progress.stage(Stage::ExtractingNatives);
        self.unpack(target, index.as_ref()).await
    }

    /// Downloads the files of the version and of its Java runtime, one stage each.
    async fn download(
        &self,
        target: InstallTarget<'_>,
        progress: &impl ProgressSink,
        cancel: &CancellationToken,
    ) -> Result<(), LaunchGameError> {
        progress.stage(Stage::DownloadingVersion);
        self.version_installer()
            .install(target, progress, cancel)
            .await?;
        progress.stage(Stage::DownloadingJava);
        self.runtime_installer()
            .install(runtime_target(target), progress, cancel)
            .await?;
        Ok(())
    }

    /// Unpacks the natives and copies the assets of a `virtual` index.
    async fn unpack(
        &self,
        target: InstallTarget<'_>,
        index: Option<&AssetIndex>,
    ) -> Result<(), LaunchGameError> {
        let archives = native_archives(target.version, target.environment)?;
        let natives = layout::natives(&target.version.id)?;
        self.ports.natives.extract(&archives, &natives)?;
        if let Some(index) = index {
            self.mirror_virtual_assets(target.version, index).await?;
        }
        Ok(())
    }

    async fn asset_index(
        &self,
        target: InstallTarget<'_>,
    ) -> Result<Option<AssetIndex>, LaunchGameError> {
        let plan = InstallPlan::for_version(target.version, target.environment)?;
        let Some(file) = plan.asset_index_file() else {
            return Ok(None);
        };
        Ok(Some(self.ports.asset_indexes.fetch(file).await?))
    }

    /// Copies each object of a `virtual` index to its name, unless the copy is there.
    async fn mirror_virtual_assets(
        &self,
        version: &ResolvedVersion,
        index: &AssetIndex,
    ) -> Result<(), LaunchGameError> {
        let Some(index_ref) = version.asset_index.as_ref() else {
            return Ok(());
        };
        if index.layout != AssetLayout::Virtual {
            return Ok(());
        }
        let folder = layout::virtual_assets(&index_ref.id)?;
        for named in &index.named {
            let copy = folder.join(&named.name);
            if self.ports.files.size_of(&copy).await? == Some(named.object.size) {
                continue;
            }
            let object = layout::asset_object(named.object.hash)?;
            self.ports.copier.copy(&object, &copy)?;
        }
        Ok(())
    }

    fn version_installer(&self) -> InstallVersion<&D, &A, &F> {
        InstallVersion::new(
            &self.ports.downloader,
            &self.ports.asset_indexes,
            &self.ports.files,
        )
        .with_concurrency(self.concurrency)
    }

    fn runtime_installer(&self) -> InstallRuntime<&D, &F, &S, &R> {
        InstallRuntime::new(
            &self.ports.downloader,
            &self.ports.files,
            &self.ports.runtimes,
            &self.ports.runtime_files,
        )
        .with_concurrency(self.concurrency)
    }
}

fn build_command(
    target: LaunchTarget<'_>,
    index: Option<&AssetIndex>,
) -> Result<LaunchCommand, LaunchError> {
    build_launch_command(&LaunchRequest {
        version: target.version,
        environment: target.environment,
        account: target.account,
        folders: target.folders,
        settings: target.settings,
        asset_layout: index
            .as_ref()
            .map_or(AssetLayout::Hashed, |index| index.layout),
    })
}

fn install_target(target: LaunchTarget<'_>) -> InstallTarget<'_> {
    InstallTarget {
        version: target.version,
        environment: target.environment,
        verification: target.verification,
    }
}

fn runtime_target(target: InstallTarget<'_>) -> RuntimeTarget<'_> {
    RuntimeTarget {
        java: &target.version.java,
        environment: target.environment,
        verification: target.verification,
    }
}

/// Why a game could not be prepared.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LaunchGameError {
    /// The command could not be built (for example, a version older than 1.6).
    #[error(transparent)]
    Launch(#[from] LaunchError),
    /// The files of the version could not be installed.
    #[error(transparent)]
    Install(#[from] InstallError),
    /// The Java runtime could not be installed.
    #[error(transparent)]
    Runtime(#[from] RuntimeInstallError),
    /// The asset index could not be read.
    #[error(transparent)]
    AssetIndex(#[from] AssetIndexError),
    /// The natives could not be unpacked.
    #[error(transparent)]
    Natives(#[from] NativesError),
    /// The data folder could not be read or written.
    #[error(transparent)]
    Storage(#[from] StorageError),
    /// A name of the version cannot be used as a path.
    #[error(transparent)]
    UnsafeName(#[from] UnsafeName),
}

#[cfg(test)]
#[path = "launch_game_tests.rs"]
mod tests;
