//! Why a use case about mods failed.

use launcher_domain::mods::{Blocker, ProjectId, SkippedMod};
use launcher_domain::relative_path::RelativePath;

use crate::activity::Busy;
use crate::ports::{
    DownloadError, IconError, InstanceStoreError, ModSourceError, ModsStoreError, StorageError,
};

/// Why mods could not be searched, planned, installed, updated or removed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ModsError {
    /// The instance cannot be read.
    #[error(transparent)]
    Instance(#[from] InstanceStoreError),
    /// The instance has no mod loader, so it cannot have mods.
    #[error("the instance has no mod loader")]
    NoLoader,
    /// The instance is installing, being changed or playing.
    #[error(transparent)]
    Busy(#[from] Busy),
    /// The mod source could not answer.
    #[error(transparent)]
    Source(#[from] ModSourceError),
    /// The list of mods of the instance cannot be read or written.
    #[error(transparent)]
    Store(#[from] ModsStoreError),
    /// The mods folder cannot be read or written.
    #[error(transparent)]
    Files(#[from] StorageError),
    /// A file could not be downloaded or did not match its hash or size.
    #[error("{path} could not be downloaded: {error}")]
    Download {
        /// Where the file was going.
        path: RelativePath,
        /// What went wrong.
        error: DownloadError,
    },
    /// There is no recipe with that identifier.
    #[error("there is no recipe {0}")]
    UnknownRecipe(String),
    /// Nothing can be installed: every mod that was asked for is left out, with its reason.
    #[error("none of the mods can be installed")]
    NothingToInstall {
        /// The mods that were asked for and why each one is left out.
        skipped: Vec<SkippedMod>,
    },
    /// The mods to remove are still needed by others that stay.
    #[error("other mods still need the mods to remove")]
    RemovalBlocked(Vec<Blocker>),
    /// None of the projects to remove is installed.
    #[error("none of the mods is installed")]
    NothingToRemove,
    /// More mods were asked for at once than one request accepts.
    #[error("at most {max} mods can be asked for at once")]
    TooManyRequested {
        /// The most a request accepts.
        max: usize,
    },
    /// The icon could not be provided.
    #[error(transparent)]
    Icon(#[from] IconError),
    /// The project has no icon.
    #[error("the project has no icon")]
    NoIcon,
    /// The operation was cancelled.
    #[error("the operation was cancelled")]
    Cancelled,
    /// The project is not known.
    #[error("the project {0} is not known")]
    UnknownProject(ProjectId),
}
