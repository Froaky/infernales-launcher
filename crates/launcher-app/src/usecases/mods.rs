//! Use cases about the mods of an instance: look for them, plan and carry out installs,
//! updates and removals, list them, and bring their icons.
//!
//! Mods are third-party code that runs with the permissions of the player, so the rules that
//! protect them are in one place and the same for every path (the player's choice, a recipe,
//! an update):
//!
//! - **The interface only names things**: projects, recipes, instances. It never sends an
//!   address or a hash; every plan is resolved again from the mod source.
//! - **Nothing is installed unverified**: each file is downloaded to a staging folder and
//!   checked against the SHA-512 and the size the source published.
//! - **Installing is all or nothing and idempotent**: files move to the game only after every
//!   one was verified, and `mods.json` says what is Infernales' and what is the player's.

mod browse;
mod error;
mod icons;
mod install;
mod list;
mod plan;
mod recipes;
mod remove;
mod resolve;

pub use browse::{GetMod, ModDetail, ModSearchResults, SearchMods, SearchQuery};
pub use error::ModsError;
pub use icons::{GetModIcon, IconAddresses};
pub use install::{InstallJob, InstallMods, ModInstallReport, ReportedMod};
pub use list::{InstalledModEntry, InstanceModsOverview, ListInstanceMods};
pub use plan::{ModPorts, ModRequest, PlanMods, UpdateScope};
pub use recipes::ListRecipes;
pub use remove::{PlanModRemoval, RemovalPreview, RemovalReport, RemoveMods};

#[cfg(test)]
#[path = "mods_tests.rs"]
mod tests;
