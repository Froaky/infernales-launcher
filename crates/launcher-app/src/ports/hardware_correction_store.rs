//! Port: where the player's corrections to the detected hardware are kept.

use launcher_domain::hardware::HardwareProfile;

/// Keeps what the player corrected by hand (`hardware.json` on disk), so a wrong detection is
/// fixed once. The stored profile only has the corrected parts set.
pub trait HardwareCorrectionStore: Sync {
    /// The saved corrections, or `None` before the player corrects anything.
    ///
    /// # Errors
    /// Returns the reason the stored corrections cannot be read.
    fn load(&self) -> Result<Option<HardwareProfile>, HardwareCorrectionError>;

    /// Remembers `correction`, replacing the previous one. Writing is atomic. A damaged file is
    /// replaced; a file from a newer launcher is never overwritten.
    ///
    /// # Errors
    /// Returns [`HardwareCorrectionError::UnsupportedSchema`] when the file is from a newer
    /// launcher, or [`HardwareCorrectionError::Storage`] when it cannot be written.
    fn save(&self, correction: &HardwareProfile) -> Result<(), HardwareCorrectionError>;
}

impl<S: HardwareCorrectionStore + ?Sized> HardwareCorrectionStore for &S {
    fn load(&self) -> Result<Option<HardwareProfile>, HardwareCorrectionError> {
        (**self).load()
    }

    fn save(&self, correction: &HardwareProfile) -> Result<(), HardwareCorrectionError> {
        (**self).save(correction)
    }
}

/// Why the stored corrections cannot be read or written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum HardwareCorrectionError {
    /// The file is damaged or does not follow the format.
    #[error("the hardware corrections file is damaged")]
    Corrupt,
    /// The file was written by a newer launcher.
    #[error("the hardware corrections file uses the newer format {version}")]
    UnsupportedSchema {
        /// The format version found.
        version: u32,
    },
    /// The data folder cannot be read or written.
    #[error("the data folder could not be read or written")]
    Storage,
}
