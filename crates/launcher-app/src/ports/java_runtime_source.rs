//! Port: where the Java runtimes and their manifests come from.

use std::future::Future;

use launcher_domain::java_runtime::{RuntimeListing, RuntimeManifest};
use launcher_domain::version::details::Download;

/// Lists the published Java runtimes and reads the manifest of one.
pub trait JavaRuntimeSource: Sync {
    /// Every runtime published, for every platform.
    fn listing(&self) -> impl Future<Output = Result<RuntimeListing, RuntimeSourceError>> + Send;

    /// The manifest at `manifest`, checked against its published hash and size.
    fn manifest(
        &self,
        manifest: &Download,
    ) -> impl Future<Output = Result<RuntimeManifest, RuntimeSourceError>> + Send;
}

impl<S: JavaRuntimeSource + ?Sized> JavaRuntimeSource for &S {
    fn listing(&self) -> impl Future<Output = Result<RuntimeListing, RuntimeSourceError>> + Send {
        (**self).listing()
    }

    fn manifest(
        &self,
        manifest: &Download,
    ) -> impl Future<Output = Result<RuntimeManifest, RuntimeSourceError>> + Send {
        (**self).manifest(manifest)
    }
}

/// Why the runtime list or a manifest could not be obtained.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RuntimeSourceError {
    /// The address is on a host that is not allowed.
    #[error("the host {host} is not on the allowed list")]
    HostNotAllowed {
        /// The refused host.
        host: String,
    },
    /// The server could not be reached or answered with an error.
    #[error("the Java runtime list could not be fetched")]
    Unreachable,
    /// The manifest does not match its published hash or size.
    #[error("the Java runtime manifest does not match its published hash")]
    HashMismatch,
    /// The document could not be understood, or names an unsafe path.
    #[error("the Java runtime data could not be understood")]
    InvalidData,
}
