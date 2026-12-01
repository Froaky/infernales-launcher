//! Fakes for downloading and for the data folder, sharing one in-memory disk.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, PoisonError};

use launcher_domain::install::plan::{ExpectedHash, PlannedFile};
use launcher_domain::integrity::{Digest, Sha1Hex, Sha512Hex, parse_checksum_file};
use launcher_domain::network::AllowedHosts;
use launcher_domain::relative_path::RelativePath;

use crate::cancellation::CancellationToken;
use crate::ports::{
    DownloadError, Downloader, FileCopier, InstalledFiles, Sha1Hasher, Sha512Hasher, StorageError,
};

const DIGEST_LENGTH: usize = 20;
const LONG_DIGEST_LENGTH: usize = 64;
const HTTPS_PREFIX: &str = "https://";

/// A deterministic stand-in for SHA-1, for tests of the inner layers, which cannot depend on
/// a hashing crate. It is **not** a cryptographic hash: it only has to tell different test
/// contents apart. Adapter tests use the real hasher.
#[derive(Debug, Clone, Copy, Default)]
pub struct FakeSha1;

impl Sha1Hasher for FakeSha1 {
    fn sha1(&self, bytes: &[u8]) -> Sha1Hex {
        let mut digest = [0_u8; DIGEST_LENGTH];
        for (position, byte) in bytes.iter().enumerate() {
            let slot = position % DIGEST_LENGTH;
            digest[slot] = digest[slot].rotate_left(3) ^ byte;
        }
        // Mix in the length so that, for example, "a" and "a\0" differ.
        for (slot, length_byte) in digest.iter_mut().zip(bytes.len().to_le_bytes()) {
            *slot ^= length_byte;
        }
        Sha1Hex::from_bytes(digest)
    }
}

impl Sha512Hasher for FakeSha1 {
    fn sha512(&self, bytes: &[u8]) -> Sha512Hex {
        let mut digest = [0_u8; LONG_DIGEST_LENGTH];
        for (position, byte) in bytes.iter().enumerate() {
            let slot = position % LONG_DIGEST_LENGTH;
            digest[slot] = digest[slot].rotate_left(5) ^ byte;
        }
        for (slot, length_byte) in digest.iter_mut().zip(bytes.len().to_le_bytes()) {
            *slot ^= length_byte;
        }
        Sha512Hex::from_bytes(digest)
    }
}

/// An in-memory data folder. Clones share the same files.
#[derive(Debug, Clone)]
pub struct InMemoryDisk<H> {
    files: Arc<Mutex<HashMap<RelativePath, Vec<u8>>>>,
    hasher: H,
}

impl<H: Sha1Hasher> InMemoryDisk<H> {
    /// An empty disk whose [`InstalledFiles::sha1_of`] uses `hasher`.
    #[must_use]
    pub fn new(hasher: H) -> Self {
        Self {
            files: Arc::default(),
            hasher,
        }
    }

    /// Writes `content` at `path`, replacing what was there.
    pub fn write(&self, path: &RelativePath, content: &[u8]) {
        self.lock().insert(path.clone(), content.to_vec());
    }

    /// The content at `path`, if any.
    #[must_use]
    pub fn read(&self, path: &RelativePath) -> Option<Vec<u8>> {
        self.lock().get(path).cloned()
    }

    /// Deletes the file at `path`, if there is one.
    pub fn remove(&self, path: &RelativePath) {
        self.lock().remove(path);
    }

    /// Every path that holds a file, sorted.
    #[must_use]
    pub fn paths(&self) -> Vec<String> {
        let mut paths: Vec<String> = self.lock().keys().map(ToString::to_string).collect();
        paths.sort();
        paths
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<RelativePath, Vec<u8>>> {
        self.files.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl<H: Sha1Hasher + Send + Sync> InstalledFiles for InMemoryDisk<H> {
    fn size_of(
        &self,
        path: &RelativePath,
    ) -> impl Future<Output = Result<Option<u64>, StorageError>> + Send {
        let size = self.read(path).map(|content| content.len() as u64);
        std::future::ready(Ok(size))
    }

    fn sha1_of(
        &self,
        path: &RelativePath,
    ) -> impl Future<Output = Result<Option<Sha1Hex>, StorageError>> + Send {
        let digest = self.read(path).map(|content| self.hasher.sha1(&content));
        std::future::ready(Ok(digest))
    }
}

/// A [`Downloader`] that serves contents from memory and writes them to an [`InMemoryDisk`].
///
/// It honours the same contract as the real one: allowed HTTPS hosts only, verification
/// before writing, cancellation. Failures can be queued per URL; they are returned, one per
/// attempt, before the content is served.
#[derive(Debug)]
pub struct FakeDownloader<H> {
    disk: InMemoryDisk<H>,
    allowed: AllowedHosts,
    served: HashMap<String, Vec<u8>>,
    failures: Mutex<HashMap<String, VecDeque<DownloadError>>>,
    attempts: Mutex<Vec<String>>,
}

impl<H: Sha1Hasher + Sha512Hasher> FakeDownloader<H> {
    /// A downloader that writes to `disk` and allows the official hosts.
    #[must_use]
    pub fn new(disk: InMemoryDisk<H>) -> Self {
        Self {
            disk,
            allowed: AllowedHosts::official(),
            served: HashMap::new(),
            failures: Mutex::default(),
            attempts: Mutex::default(),
        }
    }

    /// Serves `content` at `url`.
    #[must_use]
    pub fn serve(mut self, url: &str, content: &[u8]) -> Self {
        self.served.insert(url.to_owned(), content.to_vec());
        self
    }

    /// Makes the next attempt on `url` fail with `error`. Calls add up, in order.
    #[must_use]
    pub fn fail(self, url: &str, error: DownloadError) -> Self {
        self.failures
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry(url.to_owned())
            .or_default()
            .push_back(error);
        self
    }

    /// The URLs of every attempt so far, in order.
    #[must_use]
    pub fn attempts(&self) -> Vec<String> {
        self.attempts
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn attempt(
        &self,
        file: &PlannedFile,
        cancel: &CancellationToken,
        received: &(dyn Fn(u64) + Sync),
    ) -> Result<(), DownloadError> {
        if cancel.is_cancelled() {
            return Err(DownloadError::Cancelled);
        }
        self.check_host(&file.url)?;
        self.record(&file.url);
        if let Some(error) = self.next_failure(&file.url) {
            return Err(error);
        }
        let expected = self.expected_hash(&file.hash)?;
        let content = self.served.get(&file.url).ok_or(DownloadError::NotFound)?;
        received(content.len() as u64);
        if file.size.is_some_and(|size| size != content.len() as u64) {
            return Err(DownloadError::SizeMismatch);
        }
        let actual = match expected {
            Digest::Sha1(_) => Digest::Sha1(self.disk.hasher.sha1(content)),
            Digest::Sha512(_) => Digest::Sha512(self.disk.hasher.sha512(content)),
        };
        if actual != expected {
            return Err(DownloadError::HashMismatch);
        }
        self.disk.write(&file.destination, content);
        Ok(())
    }

    fn expected_hash(&self, hash: &ExpectedHash) -> Result<Digest, DownloadError> {
        match hash {
            ExpectedHash::Published(sha1) => Ok(Digest::Sha1(*sha1)),
            ExpectedHash::Sha512(sha512) => Ok(Digest::Sha512(*sha512)),
            ExpectedHash::MavenChecksum { url } => {
                self.check_host(url)?;
                let text = self
                    .served
                    .get(url)
                    .ok_or(DownloadError::ChecksumUnavailable)?;
                let text =
                    std::str::from_utf8(text).map_err(|_| DownloadError::ChecksumUnavailable)?;
                parse_checksum_file(text)
                    .map(Digest::Sha1)
                    .map_err(|_| DownloadError::ChecksumUnavailable)
            }
        }
    }

    /// A deliberately simple host check: enough for well-formed test URLs.
    fn check_host(&self, url: &str) -> Result<(), DownloadError> {
        let rest = url
            .strip_prefix(HTTPS_PREFIX)
            .ok_or(DownloadError::InvalidUrl)?;
        let host = rest.split('/').next().unwrap_or_default();
        if host.contains('@') {
            return Err(DownloadError::InvalidUrl);
        }
        if self.allowed.is_allowed(host) {
            Ok(())
        } else {
            Err(DownloadError::HostNotAllowed {
                host: host.to_owned(),
            })
        }
    }

    fn record(&self, url: &str) {
        self.attempts
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(url.to_owned());
    }

    fn next_failure(&self, url: &str) -> Option<DownloadError> {
        self.failures
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get_mut(url)?
            .pop_front()
    }
}

impl<H: Sha1Hasher + Sha512Hasher + Send + Sync> Downloader for FakeDownloader<H> {
    fn fetch(
        &self,
        file: &PlannedFile,
        cancel: &CancellationToken,
        received: &(dyn Fn(u64) + Sync),
    ) -> impl Future<Output = Result<(), DownloadError>> + Send {
        std::future::ready(self.attempt(file, cancel, received))
    }
}

impl<H: Sha1Hasher + Send + Sync> FileCopier for InMemoryDisk<H> {
    fn copy(&self, from: &RelativePath, to: &RelativePath) -> Result<(), StorageError> {
        let content = self.read(from).ok_or(StorageError)?;
        self.write(to, &content);
        Ok(())
    }
}
