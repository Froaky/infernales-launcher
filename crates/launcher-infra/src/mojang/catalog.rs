//! [`VersionCatalog`] backed by Mojang's public version manifest.

use launcher_app::ports::{CatalogError, VersionCatalog};
use launcher_domain::network::AllowedHosts;
use launcher_domain::version::VersionSummary;

use super::manifest::parse_manifest;
use crate::http::{UrlError, ensure_allowed_url};

const MANIFEST_URL: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

/// Reads the list of versions from Mojang's servers.
pub struct MojangVersionCatalog {
    client: reqwest::Client,
    allowed: AllowedHosts,
}

impl MojangVersionCatalog {
    /// Creates the adapter with the shared HTTP client and the allowed host list.
    #[must_use]
    pub fn new(client: reqwest::Client, allowed: AllowedHosts) -> Self {
        Self { client, allowed }
    }
}

impl VersionCatalog for MojangVersionCatalog {
    async fn fetch(&self) -> Result<Vec<VersionSummary>, CatalogError> {
        let url = ensure_allowed_url(&self.allowed, MANIFEST_URL).map_err(into_catalog_error)?;

        let response = self
            .client
            .get(url)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|_| CatalogError::Unreachable)?;
        let body = response
            .text()
            .await
            .map_err(|_| CatalogError::Unreachable)?;

        parse_manifest(&body)
    }
}

fn into_catalog_error(error: UrlError) -> CatalogError {
    match error {
        UrlError::HostNotAllowed { host } => CatalogError::HostNotAllowed { host },
        UrlError::Malformed | UrlError::NotHttps => CatalogError::InvalidData,
    }
}
