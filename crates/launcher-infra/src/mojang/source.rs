//! [`VersionSource`] backed by Mojang's servers.

use launcher_app::ports::{Sha1Hasher, VersionSource, VersionSourceError};
use launcher_domain::integrity::Sha1Hex;
use launcher_domain::network::AllowedHosts;
use launcher_domain::version::VersionId;
use launcher_domain::version::details::VersionDetails;

use super::manifest::{MANIFEST_URL, locate_version_file};
use super::version_json::parse_version_json;
use crate::http::{UrlError, ensure_allowed_url};

/// Fetches version files listed in Mojang's version manifest and checks their SHA-1.
pub struct MojangVersionSource<H> {
    client: reqwest::Client,
    allowed: AllowedHosts,
    hasher: H,
}

impl<H: Sha1Hasher> MojangVersionSource<H> {
    /// Creates the adapter with the shared HTTP client, the allowed host list and a hasher.
    #[must_use]
    pub fn new(client: reqwest::Client, allowed: AllowedHosts, hasher: H) -> Self {
        Self {
            client,
            allowed,
            hasher,
        }
    }

    /// Downloads `raw_url` after checking it is HTTPS on an allowed host.
    async fn download(&self, raw_url: &str) -> Result<Vec<u8>, VersionSourceError> {
        let url = ensure_allowed_url(&self.allowed, raw_url).map_err(into_source_error)?;
        let response = self
            .client
            .get(url)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|_| VersionSourceError::Unreachable)?;
        let body = response
            .bytes()
            .await
            .map_err(|_| VersionSourceError::Unreachable)?;
        Ok(body.to_vec())
    }
}

impl<H: Sha1Hasher + Sync> VersionSource for MojangVersionSource<H> {
    async fn fetch(&self, id: &VersionId) -> Result<VersionDetails, VersionSourceError> {
        let manifest = self.download(MANIFEST_URL).await?;
        let manifest =
            std::str::from_utf8(&manifest).map_err(|_| VersionSourceError::InvalidData)?;
        let location = locate_version_file(manifest, id)?;
        let body = self.download(&location.url).await?;
        check_version_file(&self.hasher, &body, location.sha1, id)
    }
}

/// Checks the hash of a downloaded version file before parsing it, then checks that it is the
/// requested version.
fn check_version_file(
    hasher: &impl Sha1Hasher,
    body: &[u8],
    expected: Sha1Hex,
    id: &VersionId,
) -> Result<VersionDetails, VersionSourceError> {
    if hasher.sha1(body) != expected {
        return Err(VersionSourceError::HashMismatch);
    }
    let text = std::str::from_utf8(body).map_err(|_| VersionSourceError::InvalidData)?;
    let details = parse_version_json(text).map_err(|_| VersionSourceError::InvalidData)?;
    if details.id != *id {
        return Err(VersionSourceError::InvalidData);
    }
    Ok(details)
}

fn into_source_error(error: UrlError) -> VersionSourceError {
    match error {
        UrlError::HostNotAllowed { host } => VersionSourceError::HostNotAllowed { host },
        UrlError::Malformed | UrlError::NotHttps => VersionSourceError::InvalidData,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hash::RustCryptoSha1;

    const BODY: &[u8] = br#"{ "id": "1.6.4", "mainClass": "net.minecraft.client.Main" }"#;

    fn id(raw: &str) -> VersionId {
        VersionId::parse(raw).unwrap()
    }

    fn digest_of(body: &[u8]) -> Sha1Hex {
        RustCryptoSha1.sha1(body)
    }

    #[test]
    fn accepts_a_file_that_matches_its_hash() {
        let details = check_version_file(&RustCryptoSha1, BODY, digest_of(BODY), &id("1.6.4"));

        assert_eq!(details.unwrap().id, id("1.6.4"));
    }

    #[test]
    fn rejects_a_file_whose_hash_does_not_match() {
        let tampered = br#"{ "id": "1.6.4", "mainClass": "evil.Main" }"#;

        let result = check_version_file(&RustCryptoSha1, tampered, digest_of(BODY), &id("1.6.4"));

        assert_eq!(result, Err(VersionSourceError::HashMismatch));
    }

    #[test]
    fn rejects_a_file_for_another_version() {
        let result = check_version_file(&RustCryptoSha1, BODY, digest_of(BODY), &id("1.7.10"));

        assert_eq!(result, Err(VersionSourceError::InvalidData));
    }

    #[test]
    fn rejects_a_file_that_is_not_a_version() {
        let body = b"<html>";

        let result = check_version_file(&RustCryptoSha1, body, digest_of(body), &id("1.6.4"));

        assert_eq!(result, Err(VersionSourceError::InvalidData));
    }

    #[test]
    fn maps_refused_urls_to_source_errors() {
        let host = "evil.example".to_owned();
        assert_eq!(
            into_source_error(UrlError::HostNotAllowed { host: host.clone() }),
            VersionSourceError::HostNotAllowed { host }
        );
        assert_eq!(
            into_source_error(UrlError::NotHttps),
            VersionSourceError::InvalidData
        );
    }
}
