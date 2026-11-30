//! Port: where the list of available game versions comes from.

use std::future::Future;

use launcher_domain::version::VersionSummary;

/// A source of the available Minecraft versions.
///
/// The returned future must be `Send` so use cases can run on a multi-threaded runtime.
pub trait VersionCatalog {
    /// Fetches every version the catalog knows about, newest first.
    ///
    /// # Errors
    /// Returns a [`CatalogError`] when the catalog cannot be reached or returns data that
    /// cannot be understood.
    fn fetch(&self) -> impl Future<Output = Result<Vec<VersionSummary>, CatalogError>> + Send;
}

/// Why a version catalog could not provide its versions.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CatalogError {
    /// The catalog could not be reached (offline, timeout, server error).
    #[error("the version catalog could not be reached")]
    Unreachable,
    /// The catalog answered with data that could not be understood.
    #[error("the version catalog returned data that could not be understood")]
    InvalidData,
    /// The catalog lives on a host that is not on the allowed list.
    #[error("the host {host} is not on the allowed list")]
    HostNotAllowed {
        /// The refused host.
        host: String,
    },
}
