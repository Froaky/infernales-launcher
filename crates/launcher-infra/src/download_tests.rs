use std::sync::atomic::{AtomicU64, Ordering};

use launcher_app::ports::{Sha1Hasher, Sha512Hasher};
use launcher_app::retry::{RetryPolicy, RetryingDownloader};
use launcher_app::testing::FakeSleeper;
use launcher_app::testing::contract::{Subject, check_downloader_contract};
use launcher_domain::install::plan::FileKind;
use launcher_domain::relative_path::RelativePath;

use super::*;
use crate::files::LocalFiles;
use crate::hash::{IncrementalSha1, RustCryptoSha1, RustCryptoSha512};
use crate::testing::{FakeReply, FakeTransport, TempDir, pattern_byte};

const URL: &str = "https://piston-data.mojang.com/v1/objects/abc/client.jar";
const DESTINATION: &str = "shared/versions/26.3/26.3.jar";
const CONTENT: &[u8] = b"the client jar, streamed in several small chunks";

fn planned(content: &[u8]) -> PlannedFile {
    PlannedFile {
        kind: FileKind::Client,
        url: URL.to_owned(),
        destination: RelativePath::parse(DESTINATION).unwrap(),
        hash: ExpectedHash::Published(RustCryptoSha1.sha1(content)),
        size: Some(content.len() as u64),
    }
}

fn downloader(transport: FakeTransport, dir: &TempDir) -> HttpDownloader<FakeTransport> {
    HttpDownloader::new(transport, AllowedHosts::official(), dir.path())
}

async fn fetch(downloader: &impl Downloader, file: &PlannedFile) -> Result<(), DownloadError> {
    downloader
        .fetch(file, &CancellationToken::new(), &|_| {})
        .await
}

/// Both hashes the downloader verifies, for the contract.
struct Hashes;

impl Sha1Hasher for Hashes {
    fn sha1(&self, bytes: &[u8]) -> launcher_domain::integrity::Sha1Hex {
        RustCryptoSha1.sha1(bytes)
    }
}

impl Sha512Hasher for Hashes {
    fn sha512(&self, bytes: &[u8]) -> launcher_domain::integrity::Sha512Hex {
        RustCryptoSha512.sha512(bytes)
    }
}

#[tokio::test]
async fn honours_the_downloader_contract() {
    check_downloader_contract(&Hashes, |served| {
        let dir = TempDir::new();
        let transport = served
            .iter()
            .fold(FakeTransport::new(), |transport, (url, content)| {
                transport.serve(url, content)
            });
        Subject {
            downloader: downloader(transport, &dir),
            files: LocalFiles::new(dir.path()),
            keep_alive: dir,
        }
    })
    .await;
}

#[tokio::test]
async fn writes_the_file_and_nothing_else() {
    let dir = TempDir::new();
    let received = AtomicU64::new(0);
    let count = |bytes| {
        received.fetch_add(bytes, Ordering::Relaxed);
    };
    let subject = downloader(FakeTransport::new().serve(URL, CONTENT), &dir);

    let result = subject
        .fetch(&planned(CONTENT), &CancellationToken::new(), &count)
        .await;

    assert_eq!(result, Ok(()));
    assert_eq!(dir.files(), [DESTINATION]);
    assert_eq!(
        std::fs::read(dir.path().join(DESTINATION)).unwrap(),
        CONTENT
    );
    assert_eq!(received.load(Ordering::Relaxed), CONTENT.len() as u64);
}

#[tokio::test]
async fn leaves_no_trace_of_a_corrupted_file() {
    let dir = TempDir::new();
    let corrupted = b"the client jar, streamed in several small chunkZ";
    let subject = downloader(FakeTransport::new().serve(URL, corrupted), &dir);

    let result = fetch(&subject, &planned(CONTENT)).await;

    assert_eq!(result, Err(DownloadError::HashMismatch));
    assert_eq!(dir.files(), Vec::<String>::new());
}

#[tokio::test]
async fn keeps_the_previous_file_when_the_new_one_is_corrupted() {
    let dir = TempDir::new();
    let destination = dir.path().join(DESTINATION);
    std::fs::create_dir_all(destination.parent().unwrap()).unwrap();
    std::fs::write(&destination, b"previous").unwrap();
    let mut corrupted = CONTENT.to_vec();
    corrupted[0] ^= 1;
    let subject = downloader(FakeTransport::new().serve(URL, &corrupted), &dir);

    let result = fetch(&subject, &planned(CONTENT)).await;

    assert_eq!(result, Err(DownloadError::HashMismatch));
    assert_eq!(std::fs::read(&destination).unwrap(), b"previous");
    assert_eq!(dir.files(), [DESTINATION]);
}

#[tokio::test]
async fn replaces_a_damaged_file_with_the_verified_one() {
    let dir = TempDir::new();
    let destination = dir.path().join(DESTINATION);
    std::fs::create_dir_all(destination.parent().unwrap()).unwrap();
    std::fs::write(&destination, b"damaged").unwrap();
    let subject = downloader(FakeTransport::new().serve(URL, CONTENT), &dir);

    assert_eq!(fetch(&subject, &planned(CONTENT)).await, Ok(()));
    assert_eq!(std::fs::read(&destination).unwrap(), CONTENT);
}

#[tokio::test]
async fn reports_a_connection_cut_in_the_middle_and_leaves_nothing() {
    let dir = TempDir::new();
    let transport = FakeTransport::new().reply(URL, FakeReply::cut_after(&CONTENT[..20]));
    let subject = downloader(transport, &dir);

    let result = fetch(&subject, &planned(CONTENT)).await;

    assert_eq!(result, Err(DownloadError::Interrupted));
    assert_eq!(dir.files(), Vec::<String>::new());
}

#[tokio::test]
async fn stops_reading_a_body_longer_than_announced() {
    let dir = TempDir::new();
    let transport = FakeTransport::new().reply(URL, FakeReply::generated(10_000_000));
    let subject = downloader(transport, &dir);

    let result = fetch(&subject, &planned(CONTENT)).await;

    assert_eq!(result, Err(DownloadError::SizeMismatch));
    assert_eq!(dir.files(), Vec::<String>::new());
}

#[tokio::test]
async fn classifies_error_statuses() {
    let cases = [
        (FakeReply::with_status(404, b""), DownloadError::NotFound),
        (FakeReply::with_status(410, b""), DownloadError::NotFound),
        (
            FakeReply::with_status(403, b""),
            DownloadError::Rejected { status: 403 },
        ),
        (
            FakeReply::with_status(503, b""),
            DownloadError::ServerError { status: 503 },
        ),
        (
            FakeReply::rate_limited(7),
            DownloadError::RateLimited {
                retry_after: Some(Duration::from_secs(7)),
            },
        ),
        (
            FakeReply::Fail(TransportError::Unreachable),
            DownloadError::Interrupted,
        ),
        (
            FakeReply::Fail(TransportError::RedirectRefused),
            DownloadError::RedirectRefused,
        ),
    ];
    for (reply, expected) in cases {
        let dir = TempDir::new();
        let subject = downloader(FakeTransport::new().reply(URL, reply), &dir);

        assert_eq!(fetch(&subject, &planned(CONTENT)).await, Err(expected));
        assert_eq!(dir.files(), Vec::<String>::new());
    }
}

#[tokio::test]
async fn never_contacts_a_host_that_is_not_allowed() {
    let dir = TempDir::new();
    let mut file = planned(CONTENT);
    file.url = "https://piston-data.mojang.com.evil.net/client.jar".to_owned();
    let subject = downloader(FakeTransport::new().serve(&file.url, CONTENT), &dir);

    let result = fetch(&subject, &file).await;

    assert_eq!(
        result,
        Err(DownloadError::HostNotAllowed {
            host: "piston-data.mojang.com.evil.net".to_owned()
        })
    );
    assert_eq!(subject.transport.requests(), Vec::<String>::new());
}

#[tokio::test]
async fn stops_when_cancelled_in_the_middle_of_a_file() {
    let dir = TempDir::new();
    let cancel = CancellationToken::new();
    let cancel_on_first_chunk = |_| cancel.cancel();
    let subject = downloader(FakeTransport::new().serve(URL, CONTENT), &dir);

    let result = subject
        .fetch(&planned(CONTENT), &cancel, &cancel_on_first_chunk)
        .await;

    assert_eq!(result, Err(DownloadError::Cancelled));
    assert_eq!(dir.files(), Vec::<String>::new());
}

#[tokio::test]
async fn reports_a_checksum_server_error_as_retryable() {
    let dir = TempDir::new();
    let mut file = planned(CONTENT);
    file.hash = ExpectedHash::MavenChecksum {
        url: format!("{URL}.sha1"),
    };
    let transport = FakeTransport::new()
        .serve(URL, CONTENT)
        .reply(&format!("{URL}.sha1"), FakeReply::with_status(502, b""));
    let subject = downloader(transport, &dir);

    let result = fetch(&subject, &file).await;

    assert_eq!(result, Err(DownloadError::ServerError { status: 502 }));
}

fn retrying(
    transport: FakeTransport,
    dir: &TempDir,
) -> RetryingDownloader<HttpDownloader<FakeTransport>, FakeSleeper> {
    RetryingDownloader::new(
        downloader(transport, dir),
        FakeSleeper::new(),
        RetryPolicy::default(),
    )
}

#[tokio::test]
async fn recovers_from_a_cut_and_a_server_error_when_retried() {
    let dir = TempDir::new();
    let transport = FakeTransport::new()
        .reply(URL, FakeReply::cut_after(&CONTENT[..10]))
        .reply(URL, FakeReply::with_status(500, b""))
        .reply(URL, FakeReply::ok(CONTENT));
    let subject = retrying(transport, &dir);

    assert_eq!(fetch(&subject, &planned(CONTENT)).await, Ok(()));
    assert_eq!(dir.files(), [DESTINATION]);
}

#[tokio::test]
async fn gives_up_when_the_connection_keeps_breaking() {
    let dir = TempDir::new();
    let transport = FakeTransport::new().reply(URL, FakeReply::cut_after(&CONTENT[..10]));
    let subject = retrying(transport, &dir);

    let result = fetch(&subject, &planned(CONTENT)).await;

    assert_eq!(result, Err(DownloadError::Interrupted));
    assert_eq!(dir.files(), Vec::<String>::new());
}

#[tokio::test]
async fn does_not_retry_a_missing_file() {
    let dir = TempDir::new();
    let subject = retrying(FakeTransport::new(), &dir);

    let result = fetch(&subject, &planned(CONTENT)).await;

    assert_eq!(result, Err(DownloadError::NotFound));
}

/// 64 MiB through the real streaming path. Memory stays flat because the body is generated
/// on the fly and the downloader only holds one chunk and the write buffer.
#[tokio::test]
async fn streams_a_large_file_without_holding_it() {
    const SIZE: u64 = 64 * 1024 * 1024;
    let dir = TempDir::new();
    let mut digest = IncrementalSha1::new();
    let mut chunk = Vec::with_capacity(1024 * 1024);
    for start in (0..SIZE).step_by(1024 * 1024) {
        chunk.clear();
        chunk.extend((start..start + 1024 * 1024).map(pattern_byte));
        digest.update(&chunk);
    }
    let mut file = planned(b"");
    file.hash = ExpectedHash::Published(digest.finish());
    file.size = Some(SIZE);
    let subject = downloader(
        FakeTransport::new().reply(URL, FakeReply::generated(SIZE)),
        &dir,
    );

    assert_eq!(fetch(&subject, &file).await, Ok(()));
    assert_eq!(
        std::fs::metadata(dir.path().join(DESTINATION))
            .unwrap()
            .len(),
        SIZE
    );
}

#[tokio::test]
async fn verifies_a_sha512_and_leaves_nothing_when_it_does_not_match() {
    let dir = TempDir::new();
    let transport = FakeTransport::new().serve(URL, CONTENT);
    let downloader = downloader(transport, &dir);
    let mut file = planned(CONTENT);
    file.kind = FileKind::Mod;
    file.hash = ExpectedHash::Sha512(RustCryptoSha512.sha512(CONTENT));

    assert_eq!(fetch(&downloader, &file).await, Ok(()));
    assert_eq!(dir.files(), [DESTINATION]);

    let other = TempDir::new();
    let transport = FakeTransport::new().serve(URL, CONTENT);
    let downloader = self::downloader(transport, &other);
    file.hash = ExpectedHash::Sha512(RustCryptoSha512.sha512(b"something else"));

    assert_eq!(
        fetch(&downloader, &file).await,
        Err(DownloadError::HashMismatch)
    );
    assert_eq!(other.files(), Vec::<String>::new());
}
