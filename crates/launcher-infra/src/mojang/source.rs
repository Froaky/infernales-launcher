//! [`VersionSource`] backed by Mojang's servers.

use launcher_app::ports::{Sha1Hasher, VersionSource, VersionSourceError};
use launcher_domain::integrity::Sha1Hex;
use launcher_domain::network::AllowedHosts;
use launcher_domain::version::VersionId;
use launcher_domain::version::details::VersionDetails;

use super::METADATA_LIMIT;
use super::manifest::{MANIFEST_URL, locate_version_file};
use super::version_json::parse_version_json;
use crate::http::UrlError;
use crate::transport::{FetchError, HttpTransport, ReqwestTransport, fetch_to_memory};

/// Fetches version files listed in Mojang's version manifest and checks their SHA-1.
pub struct MojangVersionSource<H, T = ReqwestTransport> {
    transport: T,
    allowed: AllowedHosts,
    hasher: H,
}

impl<H: Sha1Hasher> MojangVersionSource<H> {
    /// Creates the adapter with the shared HTTP client, the allowed host list and a hasher.
    #[must_use]
    pub fn new(client: reqwest::Client, allowed: AllowedHosts, hasher: H) -> Self {
        Self::with_transport(ReqwestTransport::new(client), allowed, hasher)
    }
}

impl<H: Sha1Hasher, T: HttpTransport> MojangVersionSource<H, T> {
    /// Creates the adapter on top of any transport.
    #[must_use]
    pub fn with_transport(transport: T, allowed: AllowedHosts, hasher: H) -> Self {
        Self {
            transport,
            allowed,
            hasher,
        }
    }

    /// Downloads `raw_url` after checking it is HTTPS on an allowed host.
    async fn download(&self, raw_url: &str) -> Result<Vec<u8>, VersionSourceError> {
        fetch_to_memory(&self.transport, &self.allowed, raw_url, METADATA_LIMIT)
            .await
            .map_err(into_source_error)
    }
}

impl<H: Sha1Hasher + Sync, T: HttpTransport> VersionSource for MojangVersionSource<H, T> {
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

fn into_source_error(error: FetchError) -> VersionSourceError {
    match error {
        FetchError::Refused(UrlError::HostNotAllowed { host }) => {
            VersionSourceError::HostNotAllowed { host }
        }
        FetchError::Refused(_) | FetchError::TooLarge => VersionSourceError::InvalidData,
        FetchError::Transport(_) | FetchError::Status(_) => VersionSourceError::Unreachable,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hash::RustCryptoSha1;
    use crate::testing::FakeTransport;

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

    const FILE_URL: &str = "https://piston-meta.mojang.com/v1/packages/x/1.6.4.json";

    fn manifest_for(sha1: Sha1Hex, url: &str) -> Vec<u8> {
        format!(
            r#"{{ "versions": [ {{ "id": "1.6.4", "type": "release",
                "url": "{url}", "sha1": "{sha1}" }} ] }}"#
        )
        .into_bytes()
    }

    fn source(transport: FakeTransport) -> MojangVersionSource<RustCryptoSha1, FakeTransport> {
        MojangVersionSource::with_transport(transport, AllowedHosts::official(), RustCryptoSha1)
    }

    #[tokio::test]
    async fn fetches_a_version_listed_in_the_manifest() {
        let transport = FakeTransport::new()
            .serve(MANIFEST_URL, &manifest_for(digest_of(BODY), FILE_URL))
            .serve(FILE_URL, BODY);

        let details = source(transport).fetch(&id("1.6.4")).await.unwrap();

        assert_eq!(details.id, id("1.6.4"));
    }

    #[tokio::test]
    async fn rejects_a_version_file_that_was_tampered_with_on_the_way() {
        let transport = FakeTransport::new()
            .serve(MANIFEST_URL, &manifest_for(digest_of(BODY), FILE_URL))
            .serve(FILE_URL, br#"{ "id": "1.6.4", "mainClass": "evil.Main" }"#);

        let result = source(transport).fetch(&id("1.6.4")).await;

        assert_eq!(result, Err(VersionSourceError::HashMismatch));
    }

    #[tokio::test]
    async fn never_requests_a_version_file_on_a_host_that_is_not_allowed() {
        let evil = "https://evil.example/1.6.4.json";
        let transport = FakeTransport::new()
            .serve(MANIFEST_URL, &manifest_for(digest_of(BODY), evil))
            .serve(evil, BODY);
        let source = source(transport);

        let result = source.fetch(&id("1.6.4")).await;

        assert_eq!(
            result,
            Err(VersionSourceError::HostNotAllowed {
                host: "evil.example".to_owned()
            })
        );
        assert_eq!(source.transport.requests(), [MANIFEST_URL]);
    }

    #[tokio::test]
    async fn reports_a_version_missing_from_the_manifest() {
        let transport =
            FakeTransport::new().serve(MANIFEST_URL, &manifest_for(digest_of(BODY), FILE_URL));

        let result = source(transport).fetch(&id("1.7.10")).await;

        assert_eq!(
            result,
            Err(VersionSourceError::NotFound { id: id("1.7.10") })
        );
    }

    #[tokio::test]
    async fn reports_an_unreachable_server() {
        let result = source(FakeTransport::new()).fetch(&id("1.6.4")).await;

        assert_eq!(result, Err(VersionSourceError::Unreachable));
    }
}
