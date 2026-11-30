//! When and how long to wait before trying a failed download again.

use std::time::Duration;

use launcher_domain::install::plan::PlannedFile;

use crate::cancellation::CancellationToken;
use crate::ports::{DownloadError, Downloader, Sleeper};

/// The retry rules of every download.
///
/// - Network failures, interrupted bodies, 5xx and 429 are retried with a growing wait.
/// - A wrong hash or size is retried **once**: it may be a corrupted transfer, but a second
///   mismatch means the server really serves something else.
/// - Anything else (a refused host, a 4xx, a missing checksum file, a disk error) is final.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
    /// Most attempts per file, the first one included.
    pub max_attempts: u32,
    /// Wait before the second attempt; it doubles on each further attempt.
    pub first_delay: Duration,
    /// Longest wait computed by doubling.
    pub max_delay: Duration,
    /// Longest wait accepted from a server's `Retry-After`.
    pub max_server_delay: Duration,
    /// Most retries after a wrong hash or size.
    pub max_integrity_retries: u32,
}

impl Default for RetryPolicy {
    /// Four attempts, waiting 0.5 s, 1 s and 2 s, and at most 30 s when a server asks.
    fn default() -> Self {
        Self {
            max_attempts: 4,
            first_delay: Duration::from_millis(500),
            max_delay: Duration::from_secs(8),
            max_server_delay: Duration::from_secs(30),
            max_integrity_retries: 1,
        }
    }
}

impl RetryPolicy {
    /// How long to wait before trying again, or `None` to give up.
    ///
    /// `attempts` counts the attempts made so far (at least one) and `integrity_failures`
    /// how many of them ended in a wrong hash or size, `error` included.
    #[must_use]
    pub fn delay_before_retry(
        &self,
        attempts: u32,
        integrity_failures: u32,
        error: &DownloadError,
    ) -> Option<Duration> {
        if attempts >= self.max_attempts {
            return None;
        }
        match error {
            DownloadError::Interrupted | DownloadError::ServerError { .. } => {
                Some(self.backoff(attempts))
            }
            DownloadError::RateLimited { retry_after } => Some(retry_after.map_or_else(
                || self.backoff(attempts),
                |wait| wait.min(self.max_server_delay),
            )),
            DownloadError::HashMismatch | DownloadError::SizeMismatch => {
                (integrity_failures <= self.max_integrity_retries).then(|| self.backoff(attempts))
            }
            _ => None,
        }
    }

    /// `first_delay`, doubled for every attempt after the first, up to `max_delay`.
    fn backoff(&self, attempts: u32) -> Duration {
        let doublings = attempts.saturating_sub(1).min(u32::BITS - 1);
        self.first_delay
            .saturating_mul(1_u32 << doublings)
            .min(self.max_delay)
    }
}

/// A [`Downloader`] that retries another one according to a [`RetryPolicy`].
#[derive(Debug)]
pub struct RetryingDownloader<D, S> {
    inner: D,
    sleeper: S,
    policy: RetryPolicy,
}

impl<D: Downloader, S: Sleeper> RetryingDownloader<D, S> {
    /// Retries `inner`, waiting with `sleeper`.
    #[must_use]
    pub fn new(inner: D, sleeper: S, policy: RetryPolicy) -> Self {
        Self {
            inner,
            sleeper,
            policy,
        }
    }
}

impl<D: Downloader, S: Sleeper> Downloader for RetryingDownloader<D, S> {
    async fn fetch(
        &self,
        file: &PlannedFile,
        cancel: &CancellationToken,
        received: &(dyn Fn(u64) + Sync),
    ) -> Result<(), DownloadError> {
        let mut attempts = 0;
        let mut integrity_failures = 0;
        loop {
            attempts += 1;
            let Err(error) = self.inner.fetch(file, cancel, received).await else {
                return Ok(());
            };
            if matches!(
                error,
                DownloadError::HashMismatch | DownloadError::SizeMismatch
            ) {
                integrity_failures += 1;
            }
            let delay = self
                .policy
                .delay_before_retry(attempts, integrity_failures, &error)
                .ok_or(error)?;
            if cancel.is_cancelled() {
                return Err(DownloadError::Cancelled);
            }
            self.sleeper.sleep(delay).await;
        }
    }
}

#[cfg(test)]
#[path = "retry_tests.rs"]
mod tests;
