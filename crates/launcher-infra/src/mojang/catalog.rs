//! [`VersionCatalog`] backed by Mojang's public version manifest.

use launcher_app::ports::{CatalogError, VersionCatalog};
use launcher_domain::network::AllowedHosts;
use launcher_domain::version::VersionSummary;

use super::METADATA_LIMIT;
use super::manifest::{MANIFEST_URL, parse_manifest};
use crate::http::UrlError;
use crate::transport::{FetchError, HttpTransport, ReqwestTransport, fetch_to_memory};

/// Reads the list of versions from Mojang's servers.
pub struct MojangVersionCatalog<T = ReqwestTransport> {
    transport: T,
    allowed: AllowedHosts,
}

impl MojangVersionCatalog {
    /// Creates the adapter with the shared HTTP client and the allowed host list.
    #[must_use]
    pub fn new(client: reqwest::Client, allowed: AllowedHosts) -> Self {
        Self::with_transport(ReqwestTransport::new(client), allowed)
    }
}

impl<T: HttpTransport> MojangVersionCatalog<T> {
    /// Creates the adapter on top of any transport.
    #[must_use]
    pub fn with_transport(transport: T, allowed: AllowedHosts) -> Self {
        Self { transport, allowed }
    }
}

impl<T: HttpTransport> VersionCatalog for MojangVersionCatalog<T> {
    async fn fetch(&self) -> Result<Vec<VersionSummary>, CatalogError> {
        let body = fetch_to_memory(&self.transport, &self.allowed, MANIFEST_URL, METADATA_LIMIT)
            .await
            .map_err(into_catalog_error)?;
        let body = std::str::from_utf8(&body).map_err(|_| CatalogError::InvalidData)?;
        parse_manifest(body)
    }
}

fn into_catalog_error(error: FetchError) -> CatalogError {
    match error {
        FetchError::Refused(UrlError::HostNotAllowed { host }) => {
            CatalogError::HostNotAllowed { host }
        }
        FetchError::Refused(_) | FetchError::TooLarge => CatalogError::InvalidData,
        FetchError::Transport(_) | FetchError::Status(_) => CatalogError::Unreachable,
    }
}

#[cfg(test)]
mod tests {
    use launcher_domain::version::VersionKind;

    use super::*;
    use crate::testing::FakeTransport;

    const MANIFEST: &[u8] = br#"{ "versions": [
        { "id": "26.3", "type": "release" },
        { "id": "26.4-pre-2", "type": "snapshot" }
    ] }"#;

    #[tokio::test]
    async fn lists_the_versions_of_the_manifest() {
        let transport = FakeTransport::new().serve(MANIFEST_URL, MANIFEST);
        let catalog = MojangVersionCatalog::with_transport(transport, AllowedHosts::official());

        let versions = catalog.fetch().await.unwrap();

        assert_eq!(versions.len(), 2);
        assert_eq!(versions[0].kind, VersionKind::Release);
    }

    #[tokio::test]
    async fn reports_an_unreachable_manifest() {
        let catalog =
            MojangVersionCatalog::with_transport(FakeTransport::new(), AllowedHosts::official());

        assert_eq!(catalog.fetch().await, Err(CatalogError::Unreachable));
    }

    #[tokio::test]
    async fn refuses_the_manifest_host_when_it_is_not_allowed() {
        let transport = FakeTransport::new().serve(MANIFEST_URL, MANIFEST);
        let allowed = AllowedHosts::from_hosts(["libraries.minecraft.net"]);
        let catalog = MojangVersionCatalog::with_transport(transport, allowed);

        assert_eq!(
            catalog.fetch().await,
            Err(CatalogError::HostNotAllowed {
                host: "piston-meta.mojang.com".to_owned()
            })
        );
    }
}
