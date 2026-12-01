//! Merging a version file over the one it inherits from (`inheritsFrom`).
//!
//! The order follows the official launcher and is what mod loaders expect:
//!
//! - **Single values** (main class, Java, client, asset index, logging): the child's value wins;
//!   when the child omits one, the parent's is kept.
//! - **Libraries**: the child's first, then the parent's. A parent library is dropped when the
//!   child already has the same one (same group, artifact and classifier, any version), so a
//!   loader can replace a library with a newer version.
//! - **Arguments**: the parent's first, then the child's. Legacy arguments (`minecraftArguments`)
//!   are a single text in Mojang's format, so a child with legacy arguments replaces the
//!   parent's instead of extending them.

use super::VersionId;
use super::arguments::{ArgumentFormat, Arguments};
use super::details::VersionDetails;
use super::library::Library;

/// Merges `child` over `parent`. The result keeps the child's identifier and inherits from
/// whatever the parent inherits from, so chains merge one link at a time.
///
/// # Errors
/// [`MergeError::NotTheParent`] when `child` does not inherit from `parent`.
pub fn merge(parent: VersionDetails, child: VersionDetails) -> Result<VersionDetails, MergeError> {
    if child.inherits_from.as_ref() != Some(&parent.id) {
        return Err(MergeError::NotTheParent);
    }
    let client_owner = inherited_client_owner(&parent, &child);
    Ok(VersionDetails {
        id: child.id,
        inherits_from: parent.inherits_from,
        main_class: child.main_class.or(parent.main_class),
        java: child.java.or(parent.java),
        client_owner,
        client: child.client.or(parent.client),
        asset_index: child.asset_index.or(parent.asset_index),
        logging: child.logging.or(parent.logging),
        libraries: merge_libraries(parent.libraries, child.libraries),
        arguments: merge_arguments(parent.arguments, child.arguments),
    })
}

/// Who holds the client jar of the merge: the child when it brings its own, otherwise the
/// version the jar comes from (the parent, or the one the parent got it from).
fn inherited_client_owner(parent: &VersionDetails, child: &VersionDetails) -> Option<VersionId> {
    if child.client.is_some() {
        return child.client_owner.clone();
    }
    parent.client.as_ref().map(|_| {
        parent
            .client_owner
            .clone()
            .unwrap_or_else(|| parent.id.clone())
    })
}

fn merge_libraries(parent: Vec<Library>, child: Vec<Library>) -> Vec<Library> {
    let inherited: Vec<Library> = parent
        .into_iter()
        .filter(|library| {
            !child
                .iter()
                .any(|own| own.coordinates.is_same_library(&library.coordinates))
        })
        .collect();
    child.into_iter().chain(inherited).collect()
}

fn merge_arguments(parent: Option<Arguments>, child: Option<Arguments>) -> Option<Arguments> {
    match (parent, child) {
        (parent, None) => parent,
        (None, child) => child,
        (Some(_), Some(child)) if child.format == ArgumentFormat::Legacy => Some(child),
        (Some(parent), Some(child)) => Some(Arguments {
            format: ArgumentFormat::Modern,
            game: parent.game.into_iter().chain(child.game).collect(),
            jvm: parent.jvm.into_iter().chain(child.jvm).collect(),
        }),
    }
}

/// Why two version files cannot be merged.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum MergeError {
    /// The child does not name the given version as its parent.
    #[error("the version does not inherit from the given parent")]
    NotTheParent,
}

#[cfg(test)]
#[path = "inheritance_tests.rs"]
mod tests;
