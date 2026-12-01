//! Use cases of "My PC": detect the computer, correct what was detected wrongly, recommend a
//! configuration for one instance, apply the rows the player ticked and undo it.
//!
//! The rules that decide what to recommend are pure and live in `launcher_domain::tuning`; this
//! module only reads and writes through ports. What it guarantees:
//!
//! - **Nothing runs until asked.** Reading the computer happens inside a use case, never at
//!   startup, and never touches the network.
//! - **Only the chosen instance and only the ticked rows change.** The interface names the
//!   settings it ticked; the values are recomputed here, never taken from the interface.
//! - **A dated copy comes first.** `options.txt` and `instance.json` are copied before anything
//!   is written, and a write that fails puts the copy back.
//! - **Mods are never installed here.** A ticked mods row only reports the recipe to offer; the
//!   player confirms it through the mods flow, which shows the plan first.
//! - **Not while the game is busy.** An instance that installs or plays is refused.

mod apply;
mod error;
mod hardware;
mod recommend;
mod undo;

pub use apply::{ApplyTuning, TuningApplied};
pub use error::{CorrectHardwareError, TuningError};
pub use hardware::{CorrectHardware, DetectHardware, HardwareReport};
pub use recommend::{RecommendTuning, TuningPorts, TuningReport};
pub use undo::UndoTuning;

#[cfg(test)]
#[path = "tuning_tests.rs"]
mod tests;
