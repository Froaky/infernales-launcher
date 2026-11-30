//! Fake [`NativesExtractor`] that records what it was asked to unpack.

use std::sync::{Mutex, PoisonError};

use launcher_domain::launch::NativeArchive;
use launcher_domain::relative_path::RelativePath;

use crate::ports::{NativesError, NativesExtractor};

/// Records each extraction as the destination and the archive paths, and can fail.
#[derive(Debug, Default)]
pub struct RecordingNativesExtractor {
    failure: Option<NativesError>,
    extractions: Mutex<Vec<(String, Vec<String>)>>,
}

impl RecordingNativesExtractor {
    /// An extractor that succeeds.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// An extractor that always fails with `error`.
    #[must_use]
    pub fn failing(error: NativesError) -> Self {
        Self {
            failure: Some(error),
            ..Self::default()
        }
    }

    /// Every extraction so far: the destination and the archives, in order.
    #[must_use]
    pub fn extractions(&self) -> Vec<(String, Vec<String>)> {
        self.extractions
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl NativesExtractor for RecordingNativesExtractor {
    fn extract(
        &self,
        archives: &[NativeArchive],
        destination: &RelativePath,
    ) -> Result<(), NativesError> {
        if let Some(error) = &self.failure {
            return Err(error.clone());
        }
        let paths = archives.iter().map(|a| a.path.to_string()).collect();
        self.extractions
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((destination.to_string(), paths));
        Ok(())
    }
}
