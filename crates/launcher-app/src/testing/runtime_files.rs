//! Fake [`RuntimeFiles`] over the in-memory disk.

use std::sync::{Mutex, PoisonError};

use launcher_domain::java_runtime::RuntimeLink;
use launcher_domain::relative_path::RelativePath;

use super::InMemoryDisk;
use crate::ports::{RuntimeFiles, Sha1Hasher, StorageError};

/// Records every operation, and makes a link by copying its target on the in-memory disk
/// (as the real adapter does on Windows).
#[derive(Debug)]
pub struct RecordingRuntimeFiles<H> {
    disk: InMemoryDisk<H>,
    operations: Mutex<Vec<String>>,
}

impl<H: Sha1Hasher> RecordingRuntimeFiles<H> {
    /// Works on `disk`.
    #[must_use]
    pub fn new(disk: InMemoryDisk<H>) -> Self {
        Self {
            disk,
            operations: Mutex::default(),
        }
    }

    /// The operations so far: `dir <path>`, `exec <path>` and `link <path> -> <target>`.
    #[must_use]
    pub fn operations(&self) -> Vec<String> {
        self.operations
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn record(&self, operation: String) {
        self.operations
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(operation);
    }
}

impl<H: Sha1Hasher + Send + Sync> RuntimeFiles for RecordingRuntimeFiles<H> {
    fn create_directory(&self, path: &RelativePath) -> Result<(), StorageError> {
        self.record(format!("dir {path}"));
        Ok(())
    }

    fn mark_executable(&self, path: &RelativePath) -> Result<(), StorageError> {
        self.disk.read(path).ok_or(StorageError)?;
        self.record(format!("exec {path}"));
        Ok(())
    }

    fn create_link(&self, link: &RuntimeLink) -> Result<(), StorageError> {
        let content = self.disk.read(&link.resolved).ok_or(StorageError)?;
        self.disk.write(&link.path, &content);
        self.record(format!("link {} -> {}", link.path, link.target));
        Ok(())
    }
}
