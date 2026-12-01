//! Mods: what a mod source publishes, and the rules for installing, removing and updating them.
//!
//! A mod is **third-party code that runs with the permissions of the player**. Everything in
//! this module is pure: it decides *what* would be installed and *why*, from data the use
//! cases fetched, and never touches the network or the disk. The checks that protect the
//! player (a verified SHA-512 and size, a sanitised file name, caps on sizes and counts) live
//! here so that every adapter gets them for free.
//!
//! | Piece | Module |
//! |---|---|
//! | Identifiers of projects and versions | [`ids`] |
//! | Projects, versions, files, dependencies, picking a version | [`project`] |
//! | Searching | [`search`] |
//! | File names that are safe on disk | [`file_name`] |
//! | The plan of an installation and its dependency resolution | [`plan`] |
//! | The mods an instance already has, removal and orphans | [`installed`] |
//! | Recipes: a goal that installs several mods | [`recipe`] |
//! | Images of mods, as the interface can show them | [`icon`] |

pub mod file_name;
pub mod icon;
pub mod ids;
pub mod installed;
pub mod plan;
pub mod project;
pub mod recipe;
pub mod search;

pub use file_name::{InvalidModFileName, ModFileName};
pub use ids::{InvalidModId, ModVersionId, ProjectId};
pub use installed::{
    Blocker, ExternalMod, InstallReason, InstalledMod, InstalledMods, ListedJar, OrphanPolicy,
    RemovalPlan,
};
pub use plan::{
    DependencyNeed, ModInstallPlan, PlanAction, PlanEntry, Resolution, SkipReason, SkippedMod,
};
pub use project::{
    Dependency, DependencyKind, ModFile, ModProject, ModTarget, ModVersion, ReleaseChannel, Side,
    select_version,
};
