//! Use case: install every file a resolved version needs.

use std::num::NonZeroUsize;

use launcher_domain::install::layout::UnsafeName;
use launcher_domain::install::plan::{InstallPlan, PlannedFile};
use launcher_domain::relative_path::RelativePath;
use launcher_domain::version::details::ResolvedVersion;
use launcher_domain::version::rules::Environment;

use super::file_installer::{
    DEFAULT_CONCURRENCY, FileInstallError, FileInstaller, InstallReport, InstallationPlan,
    Verification,
};
use crate::cancellation::CancellationToken;
use crate::ports::{
    AssetIndexError, AssetIndexSource, DownloadError, Downloader, InstalledFiles, ProgressSink,
    StorageError,
};

/// What to install: a version, for one system, checked in one way.
#[derive(Debug, Clone, Copy)]
pub struct InstallTarget<'a> {
    /// The version, with its inheritance resolved.
    pub version: &'a ResolvedVersion,
    /// The system the files are for.
    pub environment: &'a Environment,
    /// How files already on disk are checked.
    pub verification: Verification,
}

/// Plans and downloads the files of a version.
pub struct InstallVersion<D, A, F> {
    downloader: D,
    asset_indexes: A,
    files: F,
    concurrency: NonZeroUsize,
}

impl<D: Downloader, A: AssetIndexSource, F: InstalledFiles> InstallVersion<D, A, F> {
    /// Creates the use case with [`DEFAULT_CONCURRENCY`].
    #[must_use]
    pub fn new(downloader: D, asset_indexes: A, files: F) -> Self {
        Self {
            downloader,
            asset_indexes,
            files,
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

    /// Lists what an installation of `target` would download and what it would skip. Changes
    /// nothing on disk (it may fetch the asset index into memory).
    ///
    /// # Errors
    /// Returns an [`InstallError`] when the version names an unsafe path, the asset index
    /// cannot be read, or the data folder cannot be read.
    pub async fn plan(&self, target: InstallTarget<'_>) -> Result<InstallationPlan, InstallError> {
        let files = self.files_of(target).await?;
        Ok(self.installer().plan(&files, target.verification).await?)
    }

    /// Downloads every file of `target` that is not valid on disk yet.
    ///
    /// # Errors
    /// Returns the errors of [`InstallVersion::plan`], [`InstallError::Download`] for the
    /// first file that could not be downloaded, and [`InstallError::Cancelled`].
    pub async fn install(
        &self,
        target: InstallTarget<'_>,
        progress: &impl ProgressSink,
        cancel: &CancellationToken,
    ) -> Result<InstallReport, InstallError> {
        let plan = self.plan(target).await?;
        Ok(self.installer().install(&plan, progress, cancel).await?)
    }

    /// Every file of `target`: the base plan plus the objects of its asset index.
    async fn files_of(&self, target: InstallTarget<'_>) -> Result<Vec<PlannedFile>, InstallError> {
        let base = InstallPlan::for_version(target.version, target.environment)?;
        let complete = match base.asset_index_file() {
            Some(index_file) => {
                let index = self.asset_indexes.fetch(index_file).await?;
                base.with_assets(&index)?
            }
            None => base,
        };
        Ok(complete.files().to_vec())
    }

    fn installer(&self) -> FileInstaller<'_, D, F> {
        FileInstaller {
            downloader: &self.downloader,
            files: &self.files,
            concurrency: self.concurrency,
        }
    }
}

/// Why a version could not be installed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InstallError {
    /// The version names a file that cannot be placed safely.
    #[error(transparent)]
    UnsafeName(#[from] UnsafeName),
    /// The asset index could not be read.
    #[error(transparent)]
    AssetIndex(#[from] AssetIndexError),
    /// The data folder could not be read.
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

impl From<FileInstallError> for InstallError {
    fn from(error: FileInstallError) -> Self {
        match error {
            FileInstallError::Storage(error) => Self::Storage(error),
            FileInstallError::Download { path, error } => Self::Download { path, error },
            FileInstallError::Cancelled => Self::Cancelled,
        }
    }
}

#[cfg(test)]
#[path = "install_version_tests.rs"]
mod tests;
