//! Port: reading the asset index of a version.

use std::future::Future;

use launcher_domain::install::assets::AssetIndex;
use launcher_domain::install::plan::PlannedFile;

/// Reads asset indexes.
///
/// The index tells which objects to install, so it is needed to plan an installation. An
/// implementation reads it from its destination when the file there is valid and otherwise
/// fetches it from its URL, verified, **without** writing it: planning never changes the
/// disk, and the installation stores the index like any other file.
pub trait AssetIndexSource: Sync {
    /// Reads the asset index described by `file`.
    ///
    /// # Errors
    /// Returns an [`AssetIndexError`] when the index cannot be obtained or understood.
    fn fetch(
        &self,
        file: &PlannedFile,
    ) -> impl Future<Output = Result<AssetIndex, AssetIndexError>> + Send;
}

impl<A: AssetIndexSource + ?Sized> AssetIndexSource for &A {
    fn fetch(
        &self,
        file: &PlannedFile,
    ) -> impl Future<Output = Result<AssetIndex, AssetIndexError>> + Send {
        (**self).fetch(file)
    }
}

/// Why an asset index could not be read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AssetIndexError {
    /// The index lives on a host that is not on the allowed list.
    #[error("the host {host} is not on the allowed list")]
    HostNotAllowed {
        /// The refused host.
        host: String,
    },
    /// The index could not be fetched.
    #[error("the asset index could not be fetched")]
    Unreachable,
    /// The index does not match its published hash.
    #[error("the asset index does not match its published hash")]
    HashMismatch,
    /// The index could not be understood.
    #[error("the asset index could not be understood")]
    InvalidData,
}
