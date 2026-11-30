//! Use cases: one module per user goal.

mod file_installer;
mod install_runtime;
mod install_version;
mod list_versions;
mod resolve_version;

pub use file_installer::{DEFAULT_CONCURRENCY, InstallReport, InstallationPlan, Verification};
pub use install_runtime::{InstallRuntime, RuntimeInstallError, RuntimeTarget};
pub use install_version::{InstallError, InstallTarget, InstallVersion};
pub use list_versions::ListVersions;
pub use resolve_version::{MAX_INHERITANCE_DEPTH, ResolveError, ResolveVersion};
