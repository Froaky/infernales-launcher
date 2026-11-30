//! Use case: install every file a resolved version needs.

use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

use launcher_domain::install::layout::UnsafeName;
use launcher_domain::install::plan::{ExpectedHash, InstallPlan, PlannedFile};
use launcher_domain::relative_path::RelativePath;
use launcher_domain::version::details::ResolvedVersion;
use launcher_domain::version::rules::Environment;

use crate::cancellation::CancellationToken;
use crate::concurrency::try_for_each_concurrent;
use crate::ports::{
    AssetIndexError, AssetIndexSource, DownloadError, Downloader, InstalledFiles, ProgressEvent,
    ProgressSink, StorageError,
};

/// Downloads at once unless told otherwise (`docs/RENDIMIENTO.md`, section 5).
pub const DEFAULT_CONCURRENCY: NonZeroUsize = NonZeroUsize::MIN.saturating_add(7);

/// How to decide that a file already on disk does not need to be downloaded again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verification {
    /// Trust a file that exists with its published size (or exists, when no size is
    /// published). Every file reaches its destination only after its hash was checked, so
    /// this is enough unless something changed the file afterwards. It reads no file content,
    /// which matters with thousands of asset objects.
    Quick,
    /// Hash every file on disk and download again whatever does not match (repair). Files
    /// whose hash only comes from a Maven checksum file are always downloaded again, because
    /// that hash is not kept on disk.
    Full,
}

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

/// The files of an installation, split into those to download and those already valid.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InstallationPlan {
    /// Files to download.
    pub pending: Vec<PlannedFile>,
    /// Files already valid on disk.
    pub satisfied: Vec<PlannedFile>,
}

impl InstallationPlan {
    /// Bytes to download, counting only files with a published size.
    #[must_use]
    pub fn pending_bytes(&self) -> u64 {
        known_bytes(&self.pending)
    }

    /// Bytes already on disk, counting only files with a published size.
    #[must_use]
    pub fn satisfied_bytes(&self) -> u64 {
        known_bytes(&self.satisfied)
    }

    /// Files to download whose size is not published (their bytes are not counted).
    #[must_use]
    pub fn pending_without_size(&self) -> usize {
        self.pending
            .iter()
            .filter(|file| file.size.is_none())
            .count()
    }
}

fn known_bytes(files: &[PlannedFile]) -> u64 {
    files.iter().filter_map(|file| file.size).sum()
}

/// What an installation did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstallReport {
    /// Files downloaded.
    pub downloaded_files: usize,
    /// Files that were already valid.
    pub skipped_files: usize,
    /// Bytes received, retried attempts included.
    pub received_bytes: u64,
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
        let base = InstallPlan::for_version(target.version, target.environment)?;
        let complete = match base.asset_index_file() {
            Some(index_file) => {
                let index = self.asset_indexes.fetch(index_file).await?;
                base.with_assets(&index)?
            }
            None => base,
        };
        let mut plan = InstallationPlan::default();
        for file in complete.files() {
            if self.is_valid(file, target.verification).await? {
                plan.satisfied.push(file.clone());
            } else {
                plan.pending.push(file.clone());
            }
        }
        Ok(plan)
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
        let tracker = Tracker::new(&plan.pending, progress);
        try_for_each_concurrent(&plan.pending, self.concurrency, |file| {
            self.download(file, &tracker, cancel)
        })
        .await?;
        if plan.pending.is_empty() {
            tracker.report(None);
        }
        Ok(InstallReport {
            downloaded_files: plan.pending.len(),
            skipped_files: plan.satisfied.len(),
            received_bytes: tracker.bytes_done.load(Ordering::Relaxed),
        })
    }

    async fn download(
        &self,
        file: &PlannedFile,
        tracker: &Tracker<'_, impl ProgressSink>,
        cancel: &CancellationToken,
    ) -> Result<(), InstallError> {
        let received = |bytes| {
            tracker.bytes_done.fetch_add(bytes, Ordering::Relaxed);
            tracker.report(Some(&file.destination));
        };
        self.downloader
            .fetch(file, cancel, &received)
            .await
            .map_err(|error| InstallError::from_download(file, error))?;
        tracker.files_done.fetch_add(1, Ordering::Relaxed);
        tracker.report(Some(&file.destination));
        Ok(())
    }

    async fn is_valid(
        &self,
        file: &PlannedFile,
        verification: Verification,
    ) -> Result<bool, StorageError> {
        match (verification, &file.hash) {
            (Verification::Quick, _) => {
                let actual = self.files.size_of(&file.destination).await?;
                Ok(actual.is_some_and(|actual| file.size.is_none_or(|size| size == actual)))
            }
            (Verification::Full, ExpectedHash::Published(expected)) => {
                Ok(self.files.sha1_of(&file.destination).await? == Some(*expected))
            }
            (Verification::Full, ExpectedHash::MavenChecksum { .. }) => Ok(false),
        }
    }
}

/// Counters shared by the downloads running at once, and where they are reported.
struct Tracker<'a, P> {
    progress: &'a P,
    files_total: usize,
    bytes_total: u64,
    files_done: AtomicUsize,
    bytes_done: AtomicU64,
}

impl<'a, P: ProgressSink> Tracker<'a, P> {
    fn new(pending: &[PlannedFile], progress: &'a P) -> Self {
        Self {
            progress,
            files_total: pending.len(),
            bytes_total: known_bytes(pending),
            files_done: AtomicUsize::new(0),
            bytes_done: AtomicU64::new(0),
        }
    }

    fn report(&self, current: Option<&RelativePath>) {
        self.progress.report(&ProgressEvent {
            files_done: self.files_done.load(Ordering::Relaxed),
            files_total: self.files_total,
            bytes_done: self.bytes_done.load(Ordering::Relaxed),
            bytes_total: self.bytes_total,
            current,
        });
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

impl InstallError {
    fn from_download(file: &PlannedFile, error: DownloadError) -> Self {
        match error {
            DownloadError::Cancelled => Self::Cancelled,
            error => Self::Download {
                path: file.destination.clone(),
                error,
            },
        }
    }
}

#[cfg(test)]
#[path = "install_version_tests.rs"]
mod tests;
