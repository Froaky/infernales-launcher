//! Use cases: detect the computer and correct what was detected wrongly.

use launcher_domain::hardware::HardwareProfile;

use super::CorrectHardwareError;
use crate::ports::{HardwareCorrectionStore, HardwareProbe, SystemMemory};

/// What is known of the computer: what was detected, what the player corrected and the result of
/// putting the two together, which is what the rules use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HardwareReport {
    /// What was read from the computer.
    pub detected: HardwareProfile,
    /// What the player corrected by hand; only the corrected parts are set.
    pub corrections: HardwareProfile,
    /// The detected profile with the corrections on top.
    pub effective: HardwareProfile,
}

/// Reads the computer and applies the corrections of the player. Local and read-only: it makes
/// no network request, and runs only when it is asked to.
pub struct DetectHardware<P, M, C> {
    probe: P,
    memory: M,
    corrections: C,
}

impl<P: HardwareProbe, M: SystemMemory, C: HardwareCorrectionStore> DetectHardware<P, M, C> {
    /// The use case over `probe`, `memory` and the stored `corrections`.
    #[must_use]
    pub fn new(probe: P, memory: M, corrections: C) -> Self {
        Self {
            probe,
            memory,
            corrections,
        }
    }

    /// The computer as it is now. It never fails: a part that cannot be read is unset, and a
    /// corrections file that cannot be read is ignored, so the player can always correct again.
    #[must_use]
    pub fn execute(&self) -> HardwareReport {
        let detected = HardwareProfile {
            memory_mb: self.memory.total_mb(),
            ..self.probe.probe()
        };
        let corrections = self.corrections.load().ok().flatten().unwrap_or_default();
        let effective = detected.corrected_with(&corrections);
        HardwareReport {
            detected,
            corrections,
            effective,
        }
    }
}

/// Saves what the player corrected by hand. It replaces the previous corrections: to keep a
/// correction, send it again; to clear them all, send an empty profile.
pub struct CorrectHardware<C> {
    corrections: C,
}

impl<C: HardwareCorrectionStore> CorrectHardware<C> {
    /// The use case over `corrections`.
    #[must_use]
    pub fn new(corrections: C) -> Self {
        Self { corrections }
    }

    /// Checks and saves `correction`.
    ///
    /// # Errors
    /// Returns [`CorrectHardwareError::Invalid`] when something typed is not acceptable, or the
    /// reason the corrections could not be written.
    pub fn execute(&self, correction: HardwareProfile) -> Result<(), CorrectHardwareError> {
        let correction = correction.checked()?;
        self.corrections.save(&correction)?;
        Ok(())
    }
}
