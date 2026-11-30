//! Port: where the file of one game version comes from.

use std::future::Future;

use launcher_domain::version::VersionId;
use launcher_domain::version::details::VersionDetails;

/// A source of version files, such as Mojang's servers or a mod loader's metadata service.
///
/// It returns one file as published, without resolving `inheritsFrom`: following the chain is
/// the job of the [`ResolveVersion`](crate::usecases::ResolveVersion) use case.
pub trait VersionSource {
    /// Fetches and checks the file of version `id`.
    ///
    /// # Errors
    /// Returns a [`VersionSourceError`] when the version does not exist, cannot be reached or
    /// does not pass the integrity and format checks.
    fn fetch(
        &self,
        id: &VersionId,
    ) -> impl Future<Output = Result<VersionDetails, VersionSourceError>> + Send;
}

impl<S: VersionSource + ?Sized> VersionSource for &S {
    fn fetch(
        &self,
        id: &VersionId,
    ) -> impl Future<Output = Result<VersionDetails, VersionSourceError>> + Send {
        (**self).fetch(id)
    }
}

/// Why a version source could not provide a version file.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum VersionSourceError {
    /// The source does not know the version.
    #[error("the version {id} does not exist")]
    NotFound {
        /// The requested version.
        id: VersionId,
    },
    /// The source could not be reached (offline, timeout, server error).
    #[error("the version source could not be reached")]
    Unreachable,
    /// The file does not match its published hash.
    #[error("the version file does not match its published hash")]
    HashMismatch,
    /// The file could not be understood.
    #[error("the version source returned data that could not be understood")]
    InvalidData,
    /// The file lives on a host that is not on the allowed list.
    #[error("the host {host} is not on the allowed list")]
    HostNotAllowed {
        /// The refused host.
        host: String,
    },
}
