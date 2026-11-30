//! Use cases: one module per user goal.

mod install_version;
mod list_versions;
mod resolve_version;

pub use install_version::{
    DEFAULT_CONCURRENCY, InstallError, InstallReport, InstallTarget, InstallVersion,
    InstallationPlan, Verification,
};
pub use list_versions::ListVersions;
pub use resolve_version::{MAX_INHERITANCE_DEPTH, ResolveError, ResolveVersion};
