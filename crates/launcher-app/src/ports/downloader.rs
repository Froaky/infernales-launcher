//! Port: downloading one planned file to its destination, verified.

use std::future::Future;
use std::time::Duration;

use launcher_domain::install::plan::PlannedFile;

use crate::cancellation::CancellationToken;

/// Downloads a file and verifies it before it reaches its destination.
///
/// Contract, checked by `testing::contract` against every implementation:
/// - the URL (and the checksum URL, if any) is HTTPS on an allowed host, or nothing is sent;
/// - the content is checked against the expected hash and size **before** it is placed at
///   the destination; a file that does not match never appears there;
/// - a cancelled token stops the download and leaves nothing behind;
/// - `received` is called with the size of each piece as it arrives.
///
/// A single call makes a single attempt; retrying is the job of
/// [`RetryingDownloader`](crate::retry::RetryingDownloader).
pub trait Downloader: Sync {
    /// Downloads `file` to its destination.
    ///
    /// # Errors
    /// Returns a [`DownloadError`] describing why the file is not at its destination.
    fn fetch(
        &self,
        file: &PlannedFile,
        cancel: &CancellationToken,
        received: &(dyn Fn(u64) + Sync),
    ) -> impl Future<Output = Result<(), DownloadError>> + Send;
}

impl<D: Downloader + ?Sized> Downloader for &D {
    fn fetch(
        &self,
        file: &PlannedFile,
        cancel: &CancellationToken,
        received: &(dyn Fn(u64) + Sync),
    ) -> impl Future<Output = Result<(), DownloadError>> + Send {
        (**self).fetch(file, cancel, received)
    }
}

/// Why a file could not be downloaded.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DownloadError {
    /// The file lives on a host that is not on the allowed list. Nothing was sent.
    #[error("the host {host} is not on the allowed list")]
    HostNotAllowed {
        /// The refused host.
        host: String,
    },
    /// The address is not a valid HTTPS URL. Nothing was sent.
    #[error("the download address is not a valid HTTPS URL")]
    InvalidUrl,
    /// The server redirected to an address that is not allowed.
    #[error("the server redirected to an address that is not allowed")]
    RedirectRefused,
    /// The server does not have the file (404 or 410).
    #[error("the file does not exist on the server")]
    NotFound,
    /// The server refused the request with another client error status.
    #[error("the server refused the request with status {status}")]
    Rejected {
        /// HTTP status.
        status: u16,
    },
    /// The server failed with a 5xx status.
    #[error("the server failed with status {status}")]
    ServerError {
        /// HTTP status.
        status: u16,
    },
    /// The server asked to slow down (429).
    #[error("the server asked to wait before trying again")]
    RateLimited {
        /// How long the server asked to wait, if it said so.
        retry_after: Option<Duration>,
    },
    /// The server could not be reached, or the connection broke in the middle of the file.
    #[error("the connection failed or was interrupted")]
    Interrupted,
    /// The content does not match the expected hash.
    #[error("the downloaded file does not match its expected hash")]
    HashMismatch,
    /// The content does not have the expected size.
    #[error("the downloaded file does not have its expected size")]
    SizeMismatch,
    /// A library without a published hash has no usable checksum file next to it, so it
    /// cannot be verified and is not installed.
    #[error("the checksum file of the library is missing or invalid")]
    ChecksumUnavailable,
    /// The file could not be written to the data folder.
    #[error("the file could not be written to disk")]
    Storage,
    /// The operation was cancelled.
    #[error("the download was cancelled")]
    Cancelled,
}
