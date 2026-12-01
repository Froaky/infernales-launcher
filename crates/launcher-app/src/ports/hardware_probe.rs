//! Port: reading the parts of the computer.

use launcher_domain::hardware::HardwareProfile;

/// Reads the processor, the graphics adapters, the disk and the screen of the computer.
///
/// Reading is local and read-only: an implementation makes no network request and writes
/// nothing. It runs when someone asks and never in the background. A part that cannot be read
/// is left unset, so there is no error: the rules are conservative about what they do not
/// know. The total memory is not read here; it comes from [`SystemMemory`](super::SystemMemory)
/// and the profile an implementation returns leaves `memory_mb` unset.
pub trait HardwareProbe: Sync {
    /// What could be read of the computer.
    fn probe(&self) -> HardwareProfile;
}

impl<P: HardwareProbe + ?Sized> HardwareProbe for &P {
    fn probe(&self) -> HardwareProfile {
        (**self).probe()
    }
}
