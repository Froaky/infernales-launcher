//! Contract tests that every implementation of a port must pass (`AGENTS.md`, section 3, L).
//!
//! Each adapter crate runs these functions against its real implementation; this crate runs
//! them against its fakes, so the fakes cannot drift from the real behaviour.

use std::sync::atomic::{AtomicU64, Ordering};

use launcher_domain::install::plan::{ExpectedHash, FileKind, PlannedFile};
use launcher_domain::relative_path::RelativePath;

use crate::cancellation::CancellationToken;
use crate::ports::{DownloadError, Downloader, InstalledFiles, Sha1Hasher, Sha512Hasher};

/// An allowed URL used by the contract.
pub const ARTIFACT_URL: &str = "https://libraries.minecraft.net/org/example/lib/1.0/lib-1.0.jar";
/// The Maven checksum file of [`ARTIFACT_URL`].
pub const CHECKSUM_URL: &str =
    "https://libraries.minecraft.net/org/example/lib/1.0/lib-1.0.jar.sha1";
/// A URL on a host that is not allowed.
pub const FOREIGN_URL: &str = "https://evil.example/lib-1.0.jar";
/// A URL that is not HTTPS.
pub const PLAIN_HTTP_URL: &str = "http://libraries.minecraft.net/org/example/lib-1.0.jar";
/// Where the contract installs its file.
pub const DESTINATION: &str = "shared/libraries/org/example/lib/1.0/lib-1.0.jar";
/// The content served by the contract, long enough to arrive in several pieces.
pub const CONTENT: &[u8] = b"Infernales contract content: a library that arrives in pieces.";

/// What a contract run needs: the downloader under test, a view of the folder it writes to,
/// and anything that must live as long as them (a temporary folder, for example).
pub struct Subject<D, F, G> {
    /// The implementation under test.
    pub downloader: D,
    /// The data folder the downloader writes to.
    pub files: F,
    /// Kept alive until the case ends.
    pub keep_alive: G,
}

/// Runs every case of the [`Downloader`] and [`InstalledFiles`] contract.
///
/// `build` receives the `(url, content)` pairs the server must serve and returns a fresh
/// subject for each case. `hasher` must be the hash the subject uses.
///
/// # Panics
/// Panics, like any failing test, when the subject breaks the contract.
pub async fn check_downloader_contract<H, D, F, G>(
    hasher: &H,
    build: impl Fn(&[(&str, &[u8])]) -> Subject<D, F, G>,
) where
    H: Sha1Hasher + Sha512Hasher,
    D: Downloader,
    F: InstalledFiles,
{
    let checksum_file = format!(
        "{}  lib-1.0.jar
",
        hasher.sha1(CONTENT)
    );
    let served: &[(&str, &[u8])] = &[
        (ARTIFACT_URL, CONTENT),
        (CHECKSUM_URL, checksum_file.as_bytes()),
        (FOREIGN_URL, CONTENT),
        (PLAIN_HTTP_URL, CONTENT),
    ];
    for planned in verifiable_files(hasher) {
        installs_a_verified_file(&build(served), planned, hasher).await;
    }
    let not_cancelled = CancellationToken::new();
    for (planned, expected) in refused_files(hasher) {
        fails_without_leaving_the_file(&build(served), &planned, &not_cancelled, expected).await;
    }
    let cancelled = CancellationToken::new();
    cancelled.cancel();
    let [planned, ..] = verifiable_files(hasher);
    let expected = DownloadError::Cancelled;
    fails_without_leaving_the_file(&build(served), &planned, &cancelled, expected).await;
}

/// The served artifact, checked once with its published hash and once with its checksum file.
fn verifiable_files(hasher: &(impl Sha1Hasher + Sha512Hasher)) -> [PlannedFile; 3] {
    let length = CONTENT.len() as u64;
    let maven = ExpectedHash::MavenChecksum {
        url: CHECKSUM_URL.to_owned(),
    };
    [
        file(ARTIFACT_URL, published(hasher), Some(length)),
        file(ARTIFACT_URL, maven, None),
        file(ARTIFACT_URL, published_sha512(hasher), Some(length)),
    ]
}

/// Files that must be refused, with the error each one must produce.
fn refused_files(hasher: &(impl Sha1Hasher + Sha512Hasher)) -> Vec<(PlannedFile, DownloadError)> {
    let length = CONTENT.len() as u64;
    let wrong = ExpectedHash::Published(hasher.sha1(b"something else"));
    let wrong_sha512 = ExpectedHash::Sha512(hasher.sha512(b"something else"));
    let missing = format!("{ARTIFACT_URL}.missing");
    let foreign_host = DownloadError::HostNotAllowed {
        host: "evil.example".to_owned(),
    };
    vec![
        (
            file(ARTIFACT_URL, wrong, Some(length)),
            DownloadError::HashMismatch,
        ),
        (
            file(ARTIFACT_URL, wrong_sha512, Some(length)),
            DownloadError::HashMismatch,
        ),
        (
            file(ARTIFACT_URL, published_sha512(hasher), Some(length + 1)),
            DownloadError::SizeMismatch,
        ),
        (
            file(ARTIFACT_URL, published(hasher), Some(length + 1)),
            DownloadError::SizeMismatch,
        ),
        (file(FOREIGN_URL, published(hasher), None), foreign_host),
        (
            file(PLAIN_HTTP_URL, published(hasher), None),
            DownloadError::InvalidUrl,
        ),
        (
            file(&missing, published(hasher), None),
            DownloadError::NotFound,
        ),
        (
            file(ARTIFACT_URL, unserved_checksum(), None),
            DownloadError::ChecksumUnavailable,
        ),
    ]
}

fn published(hasher: &impl Sha1Hasher) -> ExpectedHash {
    ExpectedHash::Published(hasher.sha1(CONTENT))
}

fn published_sha512(hasher: &impl Sha512Hasher) -> ExpectedHash {
    ExpectedHash::Sha512(hasher.sha512(CONTENT))
}

fn file(url: &str, hash: ExpectedHash, size: Option<u64>) -> PlannedFile {
    PlannedFile {
        kind: FileKind::Library,
        url: url.to_owned(),
        destination: destination(),
        hash,
        size,
    }
}

fn unserved_checksum() -> ExpectedHash {
    ExpectedHash::MavenChecksum {
        url: format!("{ARTIFACT_URL}.missing.sha1"),
    }
}

fn destination() -> RelativePath {
    RelativePath::parse(DESTINATION).unwrap_or_else(|error| unreachable!("{error}"))
}

async fn installs_a_verified_file<D: Downloader, F: InstalledFiles, G>(
    subject: &Subject<D, F, G>,
    planned: PlannedFile,
    hasher: &impl Sha1Hasher,
) {
    let received = AtomicU64::new(0);
    let count = |bytes| {
        received.fetch_add(bytes, Ordering::Relaxed);
    };

    let result = subject
        .downloader
        .fetch(&planned, &CancellationToken::new(), &count)
        .await;

    assert_eq!(result, Ok(()), "{:?}", planned.hash);
    let length = CONTENT.len() as u64;
    assert_eq!(received.load(Ordering::Relaxed), length);
    assert_eq!(
        subject.files.size_of(&destination()).await,
        Ok(Some(length))
    );
    assert_eq!(
        subject.files.sha1_of(&destination()).await,
        Ok(Some(hasher.sha1(CONTENT)))
    );
}

async fn fails_without_leaving_the_file<D: Downloader, F: InstalledFiles, G>(
    subject: &Subject<D, F, G>,
    planned: &PlannedFile,
    cancel: &CancellationToken,
    expected: DownloadError,
) {
    let result = subject.downloader.fetch(planned, cancel, &|_| {}).await;

    assert_eq!(result, Err(expected), "{} {:?}", planned.url, planned.hash);
    assert_eq!(subject.files.size_of(&destination()).await, Ok(None));
    assert_eq!(subject.files.sha1_of(&destination()).await, Ok(None));
}
