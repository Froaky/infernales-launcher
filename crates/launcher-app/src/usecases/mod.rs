//! Use cases: one module per user goal.

mod account;
mod file_installer;
mod install_runtime;
mod install_version;
mod instances;
mod launch_game;
mod list_versions;
mod play_instance;
mod resolve_version;
mod start_game;
mod version_instance;

pub use account::{GetAccount, SelectAccount};
pub use file_installer::{DEFAULT_CONCURRENCY, InstallReport, InstallationPlan, Verification};
pub use install_runtime::{InstallRuntime, RuntimeInstallError, RuntimeTarget};
pub use install_version::{InstallError, InstallTarget, InstallVersion};
pub use instances::{
    ConfirmationRequired, CreateInstance, DeleteConfirmation, DeleteInstance, DeleteInstanceError,
    ListInstances, NewInstance, RecordPlayed,
};
pub use launch_game::{LaunchGame, LaunchGameError, LaunchPorts, LaunchPreview, LaunchTarget};
pub use list_versions::ListVersions;
pub use play_instance::{GamePreparation, Host, PlayError, PlayInstance, PlayPorts};
pub use resolve_version::{MAX_INHERITANCE_DEPTH, ResolveError, ResolveVersion};
pub use start_game::{RunningGame, start_game};
pub use version_instance::{VersionInstance, VersionInstanceError, VersionInstancePorts};
