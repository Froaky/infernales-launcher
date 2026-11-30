//! Fake [`JavaRuntimeSource`] that answers from memory.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use launcher_domain::java_runtime::{RuntimeListing, RuntimeManifest};
use launcher_domain::version::details::Download;

use crate::ports::{JavaRuntimeSource, RuntimeSourceError};

/// A [`JavaRuntimeSource`] with a fixed list and fixed manifests, keyed by their URL.
#[derive(Debug, Default)]
pub struct InMemoryJavaRuntimeSource {
    listing: RuntimeListing,
    manifests: HashMap<String, RuntimeManifest>,
    requests: Mutex<Vec<String>>,
}

impl InMemoryJavaRuntimeSource {
    /// A source that publishes `listing`.
    #[must_use]
    pub fn with_listing(listing: RuntimeListing) -> Self {
        Self {
            listing,
            ..Self::default()
        }
    }

    /// The same source, answering `manifest` for the manifest at `url`.
    #[must_use]
    pub fn serve(mut self, url: &str, manifest: RuntimeManifest) -> Self {
        self.manifests.insert(url.to_owned(), manifest);
        self
    }

    /// The manifest URLs requested so far, in order.
    #[must_use]
    pub fn requests(&self) -> Vec<String> {
        self.requests
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl JavaRuntimeSource for InMemoryJavaRuntimeSource {
    fn listing(&self) -> impl Future<Output = Result<RuntimeListing, RuntimeSourceError>> + Send {
        std::future::ready(Ok(self.listing.clone()))
    }

    fn manifest(
        &self,
        manifest: &Download,
    ) -> impl Future<Output = Result<RuntimeManifest, RuntimeSourceError>> + Send {
        self.requests
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(manifest.url.clone());
        let answer = self
            .manifests
            .get(&manifest.url)
            .cloned()
            .ok_or(RuntimeSourceError::Unreachable);
        std::future::ready(answer)
    }
}
