//! [`Downloader`] over HTTP: streamed, hashed on the fly, written atomically.
//!
//! One pass over the body: each chunk is checked against the expected size, added to the
//! digest (SHA-1 or SHA-512, whichever the source published) and written to `<destination>.part` through a fixed buffer, so memory stays flat
//! whatever the size of the file. Only a file whose size and hash match is renamed to its
//! destination. Writes use `std::fs` for the reasons given in [`crate::files`].

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use launcher_app::cancellation::CancellationToken;
use launcher_app::ports::{DownloadError, Downloader};
use launcher_domain::install::plan::{ExpectedHash, PlannedFile};
use launcher_domain::integrity::{Digest, parse_checksum_file};
use launcher_domain::network::AllowedHosts;

use crate::files::resolve;
use crate::hash::IncrementalDigest;
use crate::http::{UrlError, ensure_allowed_url};
use crate::transport::{
    FetchError, HttpTransport, ResponseBody, STATUS_OK, TransportError, fetch_to_memory,
};

/// Buffer between the received chunks and the disk.
const WRITE_BUFFER: usize = 64 * 1024;
/// Largest checksum file accepted: 40 digits, a file name and some whitespace.
const CHECKSUM_FILE_LIMIT: usize = 1024;
/// Suffix of the file a download is written to before it is verified.
const PARTIAL_SUFFIX: &str = ".part";

const NOT_FOUND: u16 = 404;
const GONE: u16 = 410;
const TOO_MANY_REQUESTS: u16 = 429;

/// Downloads planned files into a data folder.
#[derive(Debug)]
pub struct HttpDownloader<T> {
    transport: T,
    allowed: AllowedHosts,
    root: PathBuf,
}

impl<T: HttpTransport> HttpDownloader<T> {
    /// Downloads with `transport`, only from `allowed` hosts, into the data folder `root`.
    #[must_use]
    pub fn new(transport: T, allowed: AllowedHosts, root: impl Into<PathBuf>) -> Self {
        Self {
            transport,
            allowed,
            root: root.into(),
        }
    }

    /// The hash the content must have: published, or read from the Maven checksum file.
    async fn expected_hash(&self, hash: &ExpectedHash) -> Result<Digest, DownloadError> {
        let url = match hash {
            ExpectedHash::Published(sha1) => return Ok(Digest::Sha1(*sha1)),
            ExpectedHash::Sha512(sha512) => return Ok(Digest::Sha512(*sha512)),
            ExpectedHash::MavenChecksum { url } => url,
        };
        let text = fetch_to_memory(&self.transport, &self.allowed, url, CHECKSUM_FILE_LIMIT)
            .await
            .map_err(checksum_error)?;
        let text = std::str::from_utf8(&text).map_err(|_| DownloadError::ChecksumUnavailable)?;
        parse_checksum_file(text)
            .map(Digest::Sha1)
            .map_err(|_| DownloadError::ChecksumUnavailable)
    }
}

impl<T: HttpTransport> Downloader for HttpDownloader<T> {
    async fn fetch(
        &self,
        file: &PlannedFile,
        cancel: &CancellationToken,
        received: &(dyn Fn(u64) + Sync),
    ) -> Result<(), DownloadError> {
        if cancel.is_cancelled() {
            return Err(DownloadError::Cancelled);
        }
        let url = ensure_allowed_url(&self.allowed, &file.url).map_err(url_error)?;
        let expected = self.expected_hash(&file.hash).await?;
        let response = self.transport.get(&url).await.map_err(transport_error)?;
        check_status(response.status, response.retry_after)?;
        let mut partial = PartialFile::create(resolve(&self.root, &file.destination))?;
        let mut body = response.body;
        let streamed = Stream {
            expected_size: file.size,
            expected_digest: &expected,
            cancel,
            received,
        };
        let (size, digest) = streamed.copy(&mut body, &mut partial).await?;
        if file.size.is_some_and(|expected| expected != size) {
            return Err(DownloadError::SizeMismatch);
        }
        if digest != expected {
            return Err(DownloadError::HashMismatch);
        }
        partial.commit()
    }
}

/// The rules applied to each chunk of a body.
struct Stream<'a> {
    expected_size: Option<u64>,
    expected_digest: &'a Digest,
    cancel: &'a CancellationToken,
    received: &'a (dyn Fn(u64) + Sync),
}

impl Stream<'_> {
    /// Copies `body` into `partial`, returning its size and its digest.
    async fn copy(
        &self,
        body: &mut impl ResponseBody,
        partial: &mut PartialFile,
    ) -> Result<(u64, Digest), DownloadError> {
        let mut chunk = Vec::new();
        let mut digest = IncrementalDigest::matching(self.expected_digest);
        let mut size = 0_u64;
        while body.next_chunk(&mut chunk).await.map_err(transport_error)? {
            if self.cancel.is_cancelled() {
                return Err(DownloadError::Cancelled);
            }
            size += chunk.len() as u64;
            // A server sending more than announced is cut short instead of filling the disk.
            if self.expected_size.is_some_and(|expected| size > expected) {
                return Err(DownloadError::SizeMismatch);
            }
            digest.update(&chunk);
            partial.write(&chunk)?;
            (self.received)(chunk.len() as u64);
        }
        Ok((size, digest.finish()))
    }
}

/// A download in progress, written next to its destination. Unless committed, it is removed
/// when dropped, so a failed, cancelled or abandoned download leaves nothing behind.
struct PartialFile {
    writer: Option<BufWriter<File>>,
    partial: PathBuf,
    destination: PathBuf,
}

impl PartialFile {
    fn create(destination: PathBuf) -> Result<Self, DownloadError> {
        let partial = partial_path(&destination);
        if let Some(folder) = destination.parent() {
            std::fs::create_dir_all(folder).map_err(|_| DownloadError::Storage)?;
        }
        // `create` truncates a part file left by a process that was killed.
        let file = File::create(&partial).map_err(|_| DownloadError::Storage)?;
        Ok(Self {
            writer: Some(BufWriter::with_capacity(WRITE_BUFFER, file)),
            partial,
            destination,
        })
    }

    fn write(&mut self, bytes: &[u8]) -> Result<(), DownloadError> {
        let writer = self.writer.as_mut().ok_or(DownloadError::Storage)?;
        writer.write_all(bytes).map_err(|_| DownloadError::Storage)
    }

    /// Moves the verified file to its destination, replacing what was there.
    fn commit(mut self) -> Result<(), DownloadError> {
        let writer = self.writer.take().ok_or(DownloadError::Storage)?;
        // The file must be flushed and closed before it can be renamed on Windows.
        let file = writer.into_inner().map_err(|_| DownloadError::Storage)?;
        drop(file);
        std::fs::rename(&self.partial, &self.destination).map_err(|_| DownloadError::Storage)
    }
}

impl Drop for PartialFile {
    fn drop(&mut self) {
        drop(self.writer.take());
        // After a successful commit there is nothing left to remove, so the error is expected.
        let _ = std::fs::remove_file(&self.partial);
    }
}

fn partial_path(destination: &Path) -> PathBuf {
    let mut name = destination.as_os_str().to_owned();
    name.push(PARTIAL_SUFFIX);
    PathBuf::from(name)
}

fn check_status(status: u16, retry_after: Option<Duration>) -> Result<(), DownloadError> {
    match status {
        STATUS_OK => Ok(()),
        NOT_FOUND | GONE => Err(DownloadError::NotFound),
        TOO_MANY_REQUESTS => Err(DownloadError::RateLimited { retry_after }),
        500..=599 => Err(DownloadError::ServerError { status }),
        _ => Err(DownloadError::Rejected { status }),
    }
}

fn url_error(error: UrlError) -> DownloadError {
    match error {
        UrlError::HostNotAllowed { host } => DownloadError::HostNotAllowed { host },
        UrlError::Malformed | UrlError::NotHttps => DownloadError::InvalidUrl,
    }
}

fn transport_error(error: TransportError) -> DownloadError {
    match error {
        TransportError::Unreachable | TransportError::Interrupted => DownloadError::Interrupted,
        TransportError::RedirectRefused => DownloadError::RedirectRefused,
    }
}

/// A missing checksum file is final; a busy server is worth retrying.
fn checksum_error(error: FetchError) -> DownloadError {
    match error {
        FetchError::Refused(error) => url_error(error),
        FetchError::Transport(error) => transport_error(error),
        FetchError::Status(NOT_FOUND | GONE) | FetchError::TooLarge => {
            DownloadError::ChecksumUnavailable
        }
        FetchError::Status(status) => check_status(status, None)
            .err()
            .unwrap_or(DownloadError::ChecksumUnavailable),
    }
}

#[cfg(test)]
#[path = "download_tests.rs"]
mod tests;
