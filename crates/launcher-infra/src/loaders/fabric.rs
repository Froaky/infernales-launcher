//! [`ModLoaderInstaller`] backed by the Fabric metadata service (`meta.fabricmc.net`).
//!
//! Three requests, all on demand:
//!
//! | Need | Request |
//! |---|---|
//! | Supported Minecraft versions | `GET /v2/versions/game` |
//! | Loader builds for a version, newest first | `GET /v2/versions/loader/<game>` |
//! | The profile of a build | `GET /v2/versions/loader/<game>/<build>/profile/json` |
//!
//! For a Minecraft version Fabric does not support, the service answers `400` (with `[]` for
//! the list, with a short text for the profile): that is "no builds" and "unsupported", not a
//! failure.
//!
//! The profile publishes no hash of its own, so it is accepted over HTTPS from the closed
//! list of hosts and checked to be the profile that was asked for (decision 0013). The files
//! it names are verified later by the downloader.

use launcher_app::ports::{LoaderError, ModLoaderInstaller};
use launcher_domain::loader::{LoaderBuild, LoaderKind, LoaderVersion};
use launcher_domain::network::AllowedHosts;
use launcher_domain::version::VersionId;
use launcher_domain::version::details::VersionDetails;
use reqwest::Url;
use serde::Deserialize;

use crate::http::UrlError;
use crate::mojang::parse_version_json;
use crate::transport::{FetchError, HttpTransport, ReqwestTransport, fetch_to_memory};

/// Where the versioned API of the service starts.
const API_ROOT: &str = "https://meta.fabricmc.net/v2/versions";
/// Largest answer read into memory. The biggest real one (every build, with its libraries,
/// for one game version) is about 600 KB.
const METADATA_LIMIT: usize = 8 * 1024 * 1024;
/// Statuses the service uses for a game version or build it does not have.
const UNSUPPORTED_STATUSES: [u16; 2] = [400, 404];

/// Reads Fabric profiles from the Fabric metadata service.
pub struct FabricInstaller<T = ReqwestTransport> {
    transport: T,
    allowed: AllowedHosts,
}

impl FabricInstaller {
    /// Creates the adapter with the shared HTTP client and the allowed host list.
    #[must_use]
    pub fn new(client: reqwest::Client, allowed: AllowedHosts) -> Self {
        Self::with_transport(ReqwestTransport::new(client), allowed)
    }
}

impl<T: HttpTransport> FabricInstaller<T> {
    /// Creates the adapter on top of any transport.
    #[must_use]
    pub fn with_transport(transport: T, allowed: AllowedHosts) -> Self {
        Self { transport, allowed }
    }

    async fn download(&self, segments: &[&str]) -> Result<Vec<u8>, FetchError> {
        let url = api_url(segments).ok_or(FetchError::Refused(UrlError::Malformed))?;
        fetch_to_memory(&self.transport, &self.allowed, url.as_str(), METADATA_LIMIT).await
    }
}

/// `API_ROOT` followed by `segments`, each percent-encoded as one path segment, so a version
/// identifier can never add slashes or a query to the address. `.` and `..` are refused: the
/// URL rules would drop them and silently ask for another document.
fn api_url(segments: &[&str]) -> Option<Url> {
    if segments
        .iter()
        .any(|segment| matches!(*segment, "." | ".."))
    {
        return None;
    }
    let mut url = Url::parse(API_ROOT).ok()?;
    url.path_segments_mut().ok()?.extend(segments);
    Some(url)
}

impl<T: HttpTransport> ModLoaderInstaller for FabricInstaller<T> {
    fn kind(&self) -> LoaderKind {
        LoaderKind::Fabric
    }

    async fn game_versions(&self) -> Result<Vec<VersionId>, LoaderError> {
        let body = self.download(&["game"]).await.map_err(into_loader_error)?;
        let games: Vec<GameDto> =
            serde_json::from_slice(&body).map_err(|_| LoaderError::InvalidData)?;
        games
            .iter()
            .map(|game| VersionId::parse(&game.version).map_err(|_| LoaderError::InvalidData))
            .collect()
    }

    async fn builds(&self, game: &VersionId) -> Result<Vec<LoaderBuild>, LoaderError> {
        let body = match self.download(&["loader", game.as_str()]).await {
            Ok(body) => body,
            Err(FetchError::Status(status)) if UNSUPPORTED_STATUSES.contains(&status) => {
                return Ok(Vec::new());
            }
            Err(error) => return Err(into_loader_error(error)),
        };
        let entries: Vec<BuildEntryDto> =
            serde_json::from_slice(&body).map_err(|_| LoaderError::InvalidData)?;
        // A build whose name could not be part of a profile identifier cannot be installed.
        // Skipping it keeps the rest of the list usable.
        Ok(entries
            .into_iter()
            .filter_map(|entry| {
                Some(LoaderBuild {
                    version: LoaderVersion::parse(&entry.loader.version).ok()?,
                    is_stable: entry.loader.stable,
                })
            })
            .collect())
    }

    async fn profile(
        &self,
        game: &VersionId,
        build: &LoaderVersion,
    ) -> Result<VersionDetails, LoaderError> {
        let segments = ["loader", game.as_str(), build.as_str(), "profile", "json"];
        let body = match self.download(&segments).await {
            Ok(body) => body,
            Err(FetchError::Status(status)) if UNSUPPORTED_STATUSES.contains(&status) => {
                return Err(LoaderError::Unsupported {
                    game: game.clone(),
                    build: build.clone(),
                });
            }
            Err(error) => return Err(into_loader_error(error)),
        };
        let text = std::str::from_utf8(&body).map_err(|_| LoaderError::InvalidData)?;
        let details = parse_version_json(text).map_err(|_| LoaderError::InvalidData)?;
        let is_asked_for = Some(&details.id) == LoaderKind::Fabric.profile_id(game, build).as_ref()
            && details.inherits_from.as_ref() == Some(game);
        if is_asked_for {
            Ok(details)
        } else {
            Err(LoaderError::InvalidData)
        }
    }
}

fn into_loader_error(error: FetchError) -> LoaderError {
    match error {
        FetchError::Refused(UrlError::HostNotAllowed { host }) => {
            LoaderError::HostNotAllowed { host }
        }
        FetchError::Refused(_) | FetchError::TooLarge => LoaderError::InvalidData,
        FetchError::Transport(_) | FetchError::Status(_) => LoaderError::Unreachable,
    }
}

#[derive(Debug, Deserialize)]
struct GameDto {
    version: String,
}

#[derive(Debug, Deserialize)]
struct BuildEntryDto {
    loader: LoaderDto,
}

#[derive(Debug, Deserialize)]
struct LoaderDto {
    version: String,
    stable: bool,
}

#[cfg(test)]
#[path = "fabric_tests.rs"]
mod tests;
