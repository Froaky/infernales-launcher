//! Tuning: from the parts of a computer to a recommended game configuration.
//!
//! Everything here is a pure rule. The same profile and the same current settings always give the
//! same plan, and every recommendation carries its reason as a translation key, so the player
//! can read why a value was chosen. Reading the computer, reading and writing `options.txt` and
//! `instance.json`, and installing mods belong to the outer layers.
//!
//! The rules are public and small on purpose:
//!
//! 1. [`assess`] rates the computer as [`PcTier::Basic`], [`PcTier::Medium`] or [`PcTier::High`]
//!    from its graphics adapter, memory and cores, and explains each factor. The weakest known
//!    factor decides; a graphics adapter that is integrated or not recognised counts as basic.
//! 2. [`build_plan`] turns the tier and the current settings of an instance into one
//!    [`Recommendation`] per [`Setting`], each with its current value, the recommended one and
//!    the reason.
//! 3. [`TuningChanges::select`] turns the rows the player ticked into the exact changes to make.
//!
//! Adding a recommendation is adding a [`Setting`] and its rule in `rules`; see
//! `docs/ARQUITECTURA.md`.

mod changes;
mod jvm_flags;
mod options;
mod plan;
mod reason;
mod recommendation;
mod rules;
mod tier;

pub use changes::{TuningChanges, TuningValueError};
pub use options::{GameOptions, OptionChange, OptionKey};
pub use plan::{CurrentSettings, TuningPlan, build_plan};
pub use reason::Reason;
pub use recommendation::{
    GraphicsMode, ParticlesLevel, Recommendation, Setting, SettingValue, UNLIMITED_FPS,
};
pub use rules::PERFORMANCE_RECIPE;
pub use tier::{PcAssessment, PcTier, TierFactor, TierSubject, assess};

#[cfg(test)]
#[path = "tuning/plan_tests.rs"]
mod plan_tests;
