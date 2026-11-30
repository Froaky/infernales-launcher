//! Use case: obtain a version with its whole inheritance chain applied.

use launcher_domain::version::VersionId;
use launcher_domain::version::details::{IncompleteVersion, ResolvedVersion, VersionDetails};
use launcher_domain::version::inheritance::{MergeError, merge};

use crate::ports::{VersionSource, VersionSourceError};

/// Longest `inheritsFrom` chain that is followed. Real chains have one or two links (a loader
/// over a game version); the limit stops a malicious or broken source from looping forever.
pub const MAX_INHERITANCE_DEPTH: usize = 8;

/// Fetches a version and every version it inherits from, and merges them.
pub struct ResolveVersion<S> {
    source: S,
}

impl<S: VersionSource> ResolveVersion<S> {
    /// Creates the use case on top of a version source.
    #[must_use]
    pub fn new(source: S) -> Self {
        Self { source }
    }

    /// Resolves version `id`.
    ///
    /// # Errors
    /// Returns a [`ResolveError`] when a file of the chain cannot be fetched, the chain loops
    /// or is too long, or the merged result is incomplete.
    pub async fn execute(&self, id: &VersionId) -> Result<ResolvedVersion, ResolveError> {
        let requested = self.source.fetch(id).await?;
        let ancestors = self.fetch_ancestors(&requested).await?;
        let merged = merge_chain(requested, ancestors)?;
        Ok(ResolvedVersion::from_details(merged)?)
    }

    /// The versions `requested` inherits from, nearest first.
    async fn fetch_ancestors(
        &self,
        requested: &VersionDetails,
    ) -> Result<Vec<VersionDetails>, ResolveError> {
        let mut ancestors: Vec<VersionDetails> = Vec::new();
        let mut next = requested.inherits_from.clone();
        while let Some(parent) = next.take() {
            let is_repeated =
                parent == requested.id || ancestors.iter().any(|ancestor| ancestor.id == parent);
            if is_repeated {
                return Err(ResolveError::InheritanceCycle);
            }
            if ancestors.len() + 1 >= MAX_INHERITANCE_DEPTH {
                return Err(ResolveError::InheritanceTooDeep);
            }
            let details = self.source.fetch(&parent).await?;
            next.clone_from(&details.inherits_from);
            ancestors.push(details);
        }
        Ok(ancestors)
    }
}

/// Merges `requested` over its ancestors (nearest first), starting from the root.
fn merge_chain(
    requested: VersionDetails,
    mut ancestors: Vec<VersionDetails>,
) -> Result<VersionDetails, ResolveError> {
    let Some(root) = ancestors.pop() else {
        return Ok(requested);
    };
    let parent = ancestors.into_iter().rev().try_fold(root, merge)?;
    Ok(merge(parent, requested)?)
}

/// Why a version could not be resolved.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ResolveError {
    /// A file of the chain could not be obtained.
    #[error(transparent)]
    Source(#[from] VersionSourceError),
    /// The chain names a version that is already in it.
    #[error("the version inherits from itself")]
    InheritanceCycle,
    /// The chain is longer than [`MAX_INHERITANCE_DEPTH`].
    #[error("the version has too many levels of inheritance")]
    InheritanceTooDeep,
    /// A file did not match the parent it names.
    #[error(transparent)]
    Merge(#[from] MergeError),
    /// The merged version lacks required information.
    #[error(transparent)]
    Incomplete(#[from] IncompleteVersion),
}

#[cfg(test)]
#[path = "resolve_version_tests.rs"]
mod tests;
