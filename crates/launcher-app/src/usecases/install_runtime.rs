//! Use case: install the Java runtime a version asks for.

use std::num::NonZeroUsize;

use launcher_domain::install::layout::UnsafeName;
use launcher_domain::java_runtime::{JavaPlatform, RuntimeInstallation};
use launcher_domain::relative_path::RelativePath;
use launcher_domain::version::details::JavaRequirement;
use launcher_domain::version::rules::Environment;

use super::file_installer::{
    DEFAULT_CONCURRENCY, FileInstallError, FileInstaller, InstallReport, InstallationPlan,
    Verification,
};
use crate::cancellation::CancellationToken;
use crate::ports::{
    DownloadError, Downloader, InstalledFiles, JavaRuntimeSource, ProgressSink, RuntimeFiles,
    RuntimeSourceError, StorageError,
};

/// Which runtime to install, for which system, checked in which way.
#[derive(Debug, Clone, Copy)]
pub struct RuntimeTarget<'a> {
    /// The runtime the version asks for.
    pub java: &'a JavaRequirement,
    /// The system it is for.
    pub environment: &'a Environment,
    /// How files already on disk are checked.
    pub verification: Verification,
}

/// Plans and installs a Java runtime under `shared/runtimes/<component>/`.
pub struct InstallRuntime<D, F, S, R> {
    downloader: D,
    files: F,
    source: S,
    runtime_files: R,
    concurrency: NonZeroUsize,
}

impl<D, F, S, R> InstallRuntime<D, F, S, R>
where
    D: Downloader,
    F: InstalledFiles,
    S: JavaRuntimeSource,
    R: RuntimeFiles,
{
    /// Creates the use case with [`DEFAULT_CONCURRENCY`].
    #[must_use]
    pub fn new(downloader: D, files: F, source: S, runtime_files: R) -> Self {
        Self {
            downloader,
            files,
            source,
            runtime_files,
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

    /// Lists what installing the runtime of `target` would download. Writes nothing (it reads
    /// the runtime list and manifest into memory).
    ///
    /// # Errors
    /// Returns a [`RuntimeInstallError`] when no runtime is published for this system, the
    /// list or manifest cannot be read, or the data folder cannot be read.
    pub async fn plan(
        &self,
        target: RuntimeTarget<'_>,
    ) -> Result<InstallationPlan, RuntimeInstallError> {
        let installation = self.installation(target).await?;
        Ok(self
            .installer()
            .plan(&installation.files, target.verification)
            .await?)
    }

    /// Downloads the missing files of the runtime, then creates its folders, permissions and
    /// links.
    ///
    /// # Errors
    /// Returns the errors of [`InstallRuntime::plan`], [`RuntimeInstallError::Download`] for
    /// the first file that could not be downloaded, and [`RuntimeInstallError::Cancelled`].
    pub async fn install(
        &self,
        target: RuntimeTarget<'_>,
        progress: &impl ProgressSink,
        cancel: &CancellationToken,
    ) -> Result<InstallReport, RuntimeInstallError> {
        let installation = self.installation(target).await?;
        let installer = self.installer();
        let plan = installer
            .plan(&installation.files, target.verification)
            .await?;
        let report = installer.install(&plan, progress, cancel).await?;
        self.finish(&installation)?;
        Ok(report)
    }

    async fn installation(
        &self,
        target: RuntimeTarget<'_>,
    ) -> Result<RuntimeInstallation, RuntimeInstallError> {
        let component = &target.java.component;
        let candidates = JavaPlatform::candidates(target.environment);
        let listing = self.source.listing().await?;
        let release = listing.find(component, &candidates).ok_or_else(|| {
            RuntimeInstallError::NotPublished {
                component: component.clone(),
            }
        })?;
        let manifest = self.source.manifest(&release.manifest).await?;
        Ok(RuntimeInstallation::for_component(component, &manifest)?)
    }

    /// Folders first, then permissions of the downloaded files, then links to them.
    fn finish(&self, installation: &RuntimeInstallation) -> Result<(), StorageError> {
        for directory in &installation.directories {
            self.runtime_files.create_directory(directory)?;
        }
        for executable in &installation.executables {
            self.runtime_files.mark_executable(executable)?;
        }
        for link in &installation.links {
            self.runtime_files.create_link(link)?;
        }
        Ok(())
    }

    fn installer(&self) -> FileInstaller<'_, D, F> {
        FileInstaller {
            downloader: &self.downloader,
            files: &self.files,
            concurrency: self.concurrency,
        }
    }
}

/// Why a Java runtime could not be installed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RuntimeInstallError {
    /// Mojang publishes no runtime of this component for this system.
    #[error("there is no Java runtime {component} for this system")]
    NotPublished {
        /// The component the version asks for.
        component: String,
    },
    /// The runtime list or manifest could not be read.
    #[error(transparent)]
    Source(#[from] RuntimeSourceError),
    /// The component name cannot be used as a folder name.
    #[error(transparent)]
    UnsafeName(#[from] UnsafeName),
    /// The data folder could not be read or written.
    #[error(transparent)]
    Storage(#[from] StorageError),
    /// A file could not be downloaded.
    #[error("{path} could not be downloaded: {error}")]
    Download {
        /// Destination of the file.
        path: RelativePath,
        /// What went wrong.
        error: DownloadError,
    },
    /// The installation was cancelled.
    #[error("the installation was cancelled")]
    Cancelled,
}

impl From<FileInstallError> for RuntimeInstallError {
    fn from(error: FileInstallError) -> Self {
        match error {
            FileInstallError::Storage(error) => Self::Storage(error),
            FileInstallError::Download { path, error } => Self::Download { path, error },
            FileInstallError::Cancelled => Self::Cancelled,
        }
    }
}

#[cfg(test)]
#[path = "install_runtime_tests.rs"]
mod tests;
