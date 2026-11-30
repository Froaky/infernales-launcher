//! [`JavaRuntimeSource`] for the Java runtimes Mojang publishes.
//!
//! The list (`all.json`) is on `launchermeta.mojang.com`, each manifest on
//! `piston-meta.mojang.com` and the files on `piston-data.mojang.com`: all of them are on the
//! closed list of hosts. Each manifest is checked against the SHA-1 and size the list
//! publishes. Only the uncompressed (`raw`) download of each file is used; see decision 0007.

use std::collections::BTreeMap;

use launcher_app::ports::{JavaRuntimeSource, RuntimeSourceError, Sha1Hasher};
use launcher_domain::integrity::Sha1Hex;
use launcher_domain::java_runtime::{
    RuntimeEntry, RuntimeEntryKind, RuntimeListing, RuntimeManifest, RuntimeRelease, resolve_link,
};
use launcher_domain::network::AllowedHosts;
use launcher_domain::relative_path::RelativePath;
use launcher_domain::version::details::Download;
use serde::Deserialize;

use super::METADATA_LIMIT;
use crate::hash::RustCryptoSha1;
use crate::http::UrlError;
use crate::transport::{FetchError, HttpTransport, ReqwestTransport, fetch_to_memory};

/// Mojang's list of Java runtimes for every platform.
pub const RUNTIME_LIST_URL: &str = "https://launchermeta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json";

#[derive(Deserialize)]
struct ReleaseDto {
    manifest: DownloadDto,
}

#[derive(Deserialize)]
struct DownloadDto {
    url: String,
    sha1: String,
    size: u64,
}

#[derive(Deserialize)]
struct ManifestDto {
    files: BTreeMap<String, EntryDto>,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum EntryDto {
    Directory,
    File {
        #[serde(default)]
        executable: bool,
        downloads: FileDownloadsDto,
    },
    Link {
        target: String,
    },
}

#[derive(Deserialize)]
struct FileDownloadsDto {
    raw: DownloadDto,
}

/// Reads the runtime list and manifests from Mojang's servers.
#[derive(Debug)]
pub struct MojangJavaRuntimeSource<T = ReqwestTransport> {
    transport: T,
    allowed: AllowedHosts,
}

impl MojangJavaRuntimeSource {
    /// A source that uses `client`, limited to the `allowed` hosts.
    #[must_use]
    pub fn new(client: reqwest::Client, allowed: AllowedHosts) -> Self {
        Self::with_transport(ReqwestTransport::new(client), allowed)
    }
}

impl<T: HttpTransport> MojangJavaRuntimeSource<T> {
    /// A source over any transport (used by tests).
    #[must_use]
    pub fn with_transport(transport: T, allowed: AllowedHosts) -> Self {
        Self { transport, allowed }
    }

    async fn download(&self, url: &str) -> Result<Vec<u8>, RuntimeSourceError> {
        fetch_to_memory(&self.transport, &self.allowed, url, METADATA_LIMIT)
            .await
            .map_err(into_source_error)
    }
}

impl<T: HttpTransport> JavaRuntimeSource for MojangJavaRuntimeSource<T> {
    async fn listing(&self) -> Result<RuntimeListing, RuntimeSourceError> {
        parse_runtime_listing(&self.download(RUNTIME_LIST_URL).await?)
    }

    async fn manifest(&self, manifest: &Download) -> Result<RuntimeManifest, RuntimeSourceError> {
        let body = self.download(&manifest.url).await?;
        if body.len() as u64 != manifest.size || RustCryptoSha1.sha1(&body) != manifest.sha1 {
            return Err(RuntimeSourceError::HashMismatch);
        }
        parse_runtime_manifest(&body)
    }
}

/// Parses `all.json`. Platforms with no release of a component are left out.
///
/// # Errors
/// Returns [`RuntimeSourceError::InvalidData`] when the document has an unexpected shape.
pub fn parse_runtime_listing(body: &[u8]) -> Result<RuntimeListing, RuntimeSourceError> {
    let platforms: BTreeMap<String, BTreeMap<String, Vec<ReleaseDto>>> =
        serde_json::from_slice(body).map_err(|_| RuntimeSourceError::InvalidData)?;
    let mut releases = Vec::new();
    for (platform, components) in platforms {
        for (component, published) in components {
            // Mojang lists the current release first.
            let Some(release) = published.into_iter().next() else {
                continue;
            };
            releases.push(RuntimeRelease {
                platform: platform.clone(),
                component,
                manifest: to_download(release.manifest)?,
            });
        }
    }
    Ok(RuntimeListing { releases })
}

/// Parses a runtime manifest. Every path, and every link target, must stay inside the
/// runtime folder; otherwise the whole manifest is refused.
///
/// # Errors
/// Returns [`RuntimeSourceError::InvalidData`] for an unexpected shape, an invalid hash or an
/// unsafe path.
pub fn parse_runtime_manifest(body: &[u8]) -> Result<RuntimeManifest, RuntimeSourceError> {
    let manifest: ManifestDto =
        serde_json::from_slice(body).map_err(|_| RuntimeSourceError::InvalidData)?;
    let entries = manifest
        .files
        .into_iter()
        .map(|(path, entry)| to_entry(&path, entry))
        .collect::<Result<_, _>>()?;
    Ok(RuntimeManifest { entries })
}

fn to_entry(path: &str, entry: EntryDto) -> Result<RuntimeEntry, RuntimeSourceError> {
    let path = RelativePath::parse(path).map_err(|_| RuntimeSourceError::InvalidData)?;
    let kind = match entry {
        EntryDto::Directory => RuntimeEntryKind::Directory,
        EntryDto::File {
            executable,
            downloads,
        } => RuntimeEntryKind::File {
            download: to_download(downloads.raw)?,
            is_executable: executable,
        },
        EntryDto::Link { target } => {
            let resolved =
                resolve_link(&path, &target).map_err(|_| RuntimeSourceError::InvalidData)?;
            RuntimeEntryKind::Link { target, resolved }
        }
    };
    Ok(RuntimeEntry { path, kind })
}

fn to_download(dto: DownloadDto) -> Result<Download, RuntimeSourceError> {
    Ok(Download {
        sha1: Sha1Hex::parse(&dto.sha1).map_err(|_| RuntimeSourceError::InvalidData)?,
        url: dto.url,
        size: dto.size,
    })
}

fn into_source_error(error: FetchError) -> RuntimeSourceError {
    match error {
        FetchError::Refused(UrlError::HostNotAllowed { host }) => {
            RuntimeSourceError::HostNotAllowed { host }
        }
        FetchError::Refused(_) | FetchError::TooLarge => RuntimeSourceError::InvalidData,
        FetchError::Transport(_) | FetchError::Status(_) => RuntimeSourceError::Unreachable,
    }
}

#[cfg(test)]
#[path = "runtime_tests.rs"]
mod tests;
