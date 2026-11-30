//! Use cases: one module per user goal.

mod list_versions;
mod resolve_version;

pub use list_versions::ListVersions;
pub use resolve_version::{MAX_INHERITANCE_DEPTH, ResolveError, ResolveVersion};
