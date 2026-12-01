//! Launching the game: the classpath, the arguments and the complete command.
//!
//! Everything here is pure: it turns a resolved version, an account and some folders into the
//! program and the list of arguments to run. Installing files, extracting natives and running
//! the process belong to the outer layers.

mod classpath;
mod command;
mod defaults;
mod host_path;
mod jvm_arguments;
mod memory_advice;
mod natives;
mod offline_services;
mod settings;
mod variables;

pub use classpath::classpath;
pub use command::{LaunchCommand, LaunchRequest, build_launch_command};
pub use host_path::{HostPath, classpath_separator, path_separator};
pub use jvm_arguments::{JvmArguments, JvmArgumentsError};
pub use memory_advice::{
    MemoryAdvice, MemoryAdviceError, highest_memory_mb, recommended_memory_mb,
};
pub use natives::{EntryAction, NativeArchive, UnsafeEntry, entry_action, native_archives};
pub use settings::{
    DisplayMode, GameFolders, LaunchSettings, Memory, MemoryError, Resolution, ResolutionError,
};

use crate::install::layout::UnsafeName;

/// Name the game receives as `${launcher_name}` (the `minecraft.launcher.brand` property).
pub const LAUNCHER_NAME: &str = "infernales";

/// Why a launch command could not be built.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LaunchError {
    /// An argument has a `${name}` placeholder that has no value. The command is refused
    /// instead of passing the placeholder to the game.
    #[error("the version uses the launch variable {name}, which has no value")]
    MissingVariable {
        /// The placeholder name, without `${` and `}`.
        name: String,
    },
    /// The version keeps its assets in the game folder (`map_to_resources`, before 1.6),
    /// which is not supported.
    #[error("versions older than 1.6 are not supported")]
    UnsupportedAssets,
    /// The version names a file that cannot be placed safely.
    #[error(transparent)]
    UnsafeName(#[from] UnsafeName),
}
