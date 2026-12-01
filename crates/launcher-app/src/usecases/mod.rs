//! Use cases: one module per user goal.

mod account;
mod change_instance;
mod duplicate_instance;
mod file_installer;
mod install_runtime;
mod install_version;
mod instances;
mod launch_game;
mod launcher_settings;
mod list_versions;
mod memory_advice;
mod mods;
mod open_instance_folder;
mod play_instance;
mod resolve_loader;
mod resolve_version;
mod start_game;
mod tuning;
mod version_instance;

pub use account::{GetAccount, SelectAccount};
pub use change_instance::{ChangeInstanceError, RenameInstance, UpdateInstanceSettings};
pub use duplicate_instance::{DuplicateInstance, DuplicateInstanceError, DuplicatePorts};
pub use file_installer::{DEFAULT_CONCURRENCY, InstallReport, InstallationPlan, Verification};
pub use install_runtime::{InstallRuntime, RuntimeInstallError, RuntimeTarget};
pub use install_version::{InstallError, InstallTarget, InstallVersion};
pub use instances::{
    ConfirmationRequired, CreateInstance, DeleteConfirmation, DeleteInstance, DeleteInstanceError,
    ListInstances, NewInstance, RecordPlayed,
};
pub use launch_game::{LaunchGame, LaunchGameError, LaunchPorts, LaunchPreview, LaunchTarget};
pub use launcher_settings::{GetSettings, UpdateSettings};
pub use list_versions::ListVersions;
pub use memory_advice::GetMemoryAdvice;
pub use mods::{
    GetMod, GetModIcon, IconAddresses, InstallJob, InstallMods, InstalledModEntry,
    InstanceModsOverview, ListInstanceMods, ListRecipes, ModDetail, ModInstallReport, ModPorts,
    ModRequest, ModSearchResults, ModsError, PlanModRemoval, PlanMods, RemovalPreview,
    RemovalReport, RemoveMods, ReportedMod, SearchMods, SearchQuery, UpdateScope,
};
pub use open_instance_folder::{InstanceFolder, OpenInstanceFolder, OpenInstanceFolderError};
pub use play_instance::{GamePreparation, Host, PlayError, PlayInstance, PlayPorts};
pub use resolve_loader::{LoaderOption, ResolveLoader, ResolveLoaderError};
pub use resolve_version::{MAX_INHERITANCE_DEPTH, ResolveError, ResolveVersion};
pub use start_game::{RunningGame, start_game};
pub use tuning::{
    ApplyTuning, CorrectHardware, CorrectHardwareError, DetectHardware, HardwareReport,
    RecommendTuning, TuningApplied, TuningError, TuningPorts, TuningReport, UndoTuning,
};
pub use version_instance::{
    VersionInstance, VersionInstanceError, VersionInstancePorts, implicit_name,
};
