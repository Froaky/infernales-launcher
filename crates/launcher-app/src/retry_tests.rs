use launcher_domain::install::plan::{ExpectedHash, FileKind};
use launcher_domain::relative_path::RelativePath;

use super::*;
use crate::ports::{InstalledFiles, Sha1Hasher};
use crate::testing::{FakeDownloader, FakeSha1, FakeSleeper, InMemoryDisk};

const URL: &str = "https://libraries.minecraft.net/a/a/1/a-1.jar";
const CONTENT: &[u8] = b"library content";

fn ms(millis: u64) -> Duration {
    Duration::from_millis(millis)
}

fn planned() -> PlannedFile {
    PlannedFile {
        kind: FileKind::Library,
        url: URL.to_owned(),
        destination: RelativePath::parse("shared/libraries/a/a/1/a-1.jar").unwrap(),
        hash: ExpectedHash::Published(FakeSha1.sha1(CONTENT)),
        size: Some(CONTENT.len() as u64),
    }
}

struct Setup {
    disk: InMemoryDisk<FakeSha1>,
    retrying: RetryingDownloader<FakeDownloader<FakeSha1>, FakeSleeper>,
}

fn setup(failures: &[DownloadError], sleeper: FakeSleeper) -> Setup {
    let disk = InMemoryDisk::new(FakeSha1);
    let fake = failures.iter().fold(
        FakeDownloader::new(disk.clone()).serve(URL, CONTENT),
        |fake, error| fake.fail(URL, error.clone()),
    );
    Setup {
        disk,
        retrying: RetryingDownloader::new(fake, sleeper, RetryPolicy::default()),
    }
}

async fn fetch(setup: &Setup, cancel: &CancellationToken) -> Result<(), DownloadError> {
    setup.retrying.fetch(&planned(), cancel, &|_| {}).await
}

#[tokio::test]
async fn recovers_after_transient_failures_waiting_longer_each_time() {
    let failures = [
        DownloadError::Interrupted,
        DownloadError::ServerError { status: 503 },
        DownloadError::Interrupted,
    ];
    let setup = setup(&failures, FakeSleeper::new());

    let result = fetch(&setup, &CancellationToken::new()).await;

    assert_eq!(result, Ok(()));
    assert_eq!(
        setup.retrying.sleeper.waits(),
        [ms(500), ms(1000), ms(2000)]
    );
    assert_eq!(
        setup.disk.size_of(&planned().destination).await,
        Ok(Some(CONTENT.len() as u64))
    );
}

#[tokio::test]
async fn gives_up_after_four_attempts() {
    let failures = vec![DownloadError::Interrupted; 4];
    let setup = setup(&failures, FakeSleeper::new());

    let result = fetch(&setup, &CancellationToken::new()).await;

    assert_eq!(result, Err(DownloadError::Interrupted));
    assert_eq!(setup.retrying.inner.attempts().len(), 4);
    assert_eq!(setup.retrying.sleeper.waits().len(), 3);
    assert_eq!(setup.disk.paths(), Vec::<String>::new());
}

#[tokio::test]
async fn honours_the_wait_a_server_asks_for_up_to_a_limit() {
    let failures = [
        DownloadError::RateLimited {
            retry_after: Some(Duration::from_secs(3)),
        },
        DownloadError::RateLimited {
            retry_after: Some(Duration::from_secs(600)),
        },
        DownloadError::RateLimited { retry_after: None },
    ];
    let setup = setup(&failures, FakeSleeper::new());

    let result = fetch(&setup, &CancellationToken::new()).await;

    assert_eq!(result, Ok(()));
    assert_eq!(
        setup.retrying.sleeper.waits(),
        [ms(3000), ms(30_000), ms(2000)]
    );
}

#[tokio::test]
async fn does_not_retry_final_errors() {
    for error in [
        DownloadError::NotFound,
        DownloadError::Rejected { status: 403 },
        DownloadError::HostNotAllowed {
            host: "evil.example".to_owned(),
        },
        DownloadError::InvalidUrl,
        DownloadError::RedirectRefused,
        DownloadError::ChecksumUnavailable,
        DownloadError::Storage,
    ] {
        let setup = setup(std::slice::from_ref(&error), FakeSleeper::new());

        let result = fetch(&setup, &CancellationToken::new()).await;

        assert_eq!(result, Err(error));
        assert_eq!(setup.retrying.inner.attempts().len(), 1);
        assert_eq!(setup.retrying.sleeper.waits(), Vec::<Duration>::new());
    }
}

#[tokio::test]
async fn retries_a_wrong_hash_only_once() {
    let failures = [DownloadError::HashMismatch, DownloadError::SizeMismatch];
    let setup = setup(&failures, FakeSleeper::new());

    let result = fetch(&setup, &CancellationToken::new()).await;

    assert_eq!(result, Err(DownloadError::SizeMismatch));
    assert_eq!(setup.retrying.inner.attempts().len(), 2);
}

#[tokio::test]
async fn recovers_when_a_wrong_hash_was_a_one_off_corruption() {
    let setup = setup(&[DownloadError::HashMismatch], FakeSleeper::new());

    assert_eq!(fetch(&setup, &CancellationToken::new()).await, Ok(()));
}

#[tokio::test]
async fn stops_when_cancelled_during_a_wait() {
    let cancel = CancellationToken::new();
    let setup = setup(
        &[DownloadError::Interrupted],
        FakeSleeper::cancelling(cancel.clone()),
    );

    let result = fetch(&setup, &cancel).await;

    assert_eq!(result, Err(DownloadError::Cancelled));
    assert_eq!(setup.retrying.inner.attempts().len(), 1);
}

#[tokio::test]
async fn does_not_wait_when_already_cancelled() {
    let cancel = CancellationToken::new();
    cancel.cancel();
    let setup = setup(&[], FakeSleeper::new());

    assert_eq!(fetch(&setup, &cancel).await, Err(DownloadError::Cancelled));
    assert_eq!(setup.retrying.sleeper.waits(), Vec::<Duration>::new());
}

#[test]
fn caps_the_computed_wait() {
    let policy = RetryPolicy {
        max_attempts: 40,
        ..RetryPolicy::default()
    };

    let wait = policy.delay_before_retry(30, 0, &DownloadError::Interrupted);

    assert_eq!(wait, Some(Duration::from_secs(8)));
}
