//! Fake [`AssetIndexSource`] that answers from memory.

use std::sync::{Mutex, PoisonError};

use launcher_domain::install::assets::AssetIndex;
use launcher_domain::install::plan::PlannedFile;

use crate::ports::{AssetIndexError, AssetIndexSource};

/// An [`AssetIndexSource`] that always returns the same index, or the same error, and
/// records which index files it was asked for.
#[derive(Debug)]
pub struct InMemoryAssetIndexSource {
    answer: Result<AssetIndex, AssetIndexError>,
    requests: Mutex<Vec<String>>,
}

impl InMemoryAssetIndexSource {
    /// A source that returns `index`.
    #[must_use]
    pub fn with_index(index: AssetIndex) -> Self {
        Self {
            answer: Ok(index),
            requests: Mutex::default(),
        }
    }

    /// A source that always fails with `error`.
    #[must_use]
    pub fn failing(error: AssetIndexError) -> Self {
        Self {
            answer: Err(error),
            requests: Mutex::default(),
        }
    }

    /// The destinations of the index files requested so far.
    #[must_use]
    pub fn requests(&self) -> Vec<String> {
        self.requests
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl AssetIndexSource for InMemoryAssetIndexSource {
    fn fetch(
        &self,
        file: &PlannedFile,
    ) -> impl Future<Output = Result<AssetIndex, AssetIndexError>> + Send {
        self.requests
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(file.destination.to_string());
        std::future::ready(self.answer.clone())
    }
}
