//! Installing a list of planned files: skip what is already valid, download the rest.
//!
//! Shared by every use case that installs files (a version, a Java runtime), so all of them
//! verify, count progress and download concurrently in the same way.

use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

use launcher_domain::install::plan::{ExpectedHash, PlannedFile};
use launcher_domain::relative_path::RelativePath;

use crate::cancellation::CancellationToken;
use crate::concurrency::try_for_each_concurrent;
use crate::ports::{
    DownloadError, Downloader, InstalledFiles, ProgressEvent, ProgressSink, StorageError,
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

/// Why a list of files could not be installed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum FileInstallError {
    /// The data folder could not be read.
    Storage(StorageError),
    /// A file could not be downloaded.
    Download {
        /// Destination of the file.
        path: RelativePath,
        /// What went wrong.
        error: DownloadError,
    },
    /// The installation was cancelled.
    Cancelled,
}

impl From<StorageError> for FileInstallError {
    fn from(error: StorageError) -> Self {
        Self::Storage(error)
    }
}

/// Checks and downloads planned files with the given ports.
pub(crate) struct FileInstaller<'a, D, F> {
    pub downloader: &'a D,
    pub files: &'a F,
    pub concurrency: NonZeroUsize,
}

impl<D: Downloader, F: InstalledFiles> FileInstaller<'_, D, F> {
    /// Splits `files` into those to download and those already valid. Reads, never writes.
    pub async fn plan(
        &self,
        files: &[PlannedFile],
        verification: Verification,
    ) -> Result<InstallationPlan, StorageError> {
        let mut plan = InstallationPlan::default();
        for file in files {
            if self.is_valid(file, verification).await? {
                plan.satisfied.push(file.clone());
            } else {
                plan.pending.push(file.clone());
            }
        }
        Ok(plan)
    }

    /// Downloads the pending files of `plan`.
    pub async fn install(
        &self,
        plan: &InstallationPlan,
        progress: &impl ProgressSink,
        cancel: &CancellationToken,
    ) -> Result<InstallReport, FileInstallError> {
        Downloading {
            downloader: self.downloader,
            concurrency: self.concurrency,
        }
        .download_pending(plan, progress, cancel)
        .await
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
            // Neither hash is available on disk: a SHA-512 would need its own read of the
            // file, and mods are never repaired this way (they are checked when installed).
            (Verification::Full, ExpectedHash::MavenChecksum { .. } | ExpectedHash::Sha512(_)) => {
                Ok(false)
            }
        }
    }
}

/// Downloads files with a downloader, a few at a time. It needs no view of the data folder, so
/// use cases that stage their files elsewhere (mods) share it with the installer of versions.
pub(crate) struct Downloading<'a, D> {
    pub downloader: &'a D,
    pub concurrency: NonZeroUsize,
}

impl<D: Downloader> Downloading<'_, D> {
    /// Downloads the pending files of `plan`, at most `concurrency` at a time, counting
    /// progress and stopping at the first failure or when `cancel` is cancelled.
    pub async fn download_pending(
        &self,
        plan: &InstallationPlan,
        progress: &impl ProgressSink,
        cancel: &CancellationToken,
    ) -> Result<InstallReport, FileInstallError> {
        let tracker = Tracker::new(&plan.pending, progress);
        try_for_each_concurrent(&plan.pending, self.concurrency, |file| {
            download_one(self.downloader, file, &tracker, cancel)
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
}

async fn download_one<D: Downloader>(
    downloader: &D,
    file: &PlannedFile,
    tracker: &Tracker<'_, impl ProgressSink>,
    cancel: &CancellationToken,
) -> Result<(), FileInstallError> {
    let received = |bytes| {
        tracker.bytes_done.fetch_add(bytes, Ordering::Relaxed);
        tracker.report(Some(&file.destination));
    };
    downloader
        .fetch(file, cancel, &received)
        .await
        .map_err(|error| match error {
            DownloadError::Cancelled => FileInstallError::Cancelled,
            error => FileInstallError::Download {
                path: file.destination.clone(),
                error,
            },
        })?;
    tracker.files_done.fetch_add(1, Ordering::Relaxed);
    tracker.report(Some(&file.destination));
    Ok(())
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
