//! What the player's computer is made of, as far as it could be read.
//!
//! Every field is optional: a part that could not be read is simply unknown, and the rules in
//! [`tuning`](crate::tuning) fall back to conservative values for it. The profile is plain data;
//! reading the computer belongs to the adapters, and nothing here leaves the computer.

mod gpu;

pub use gpu::{GPU_FAMILIES, GpuClass, GpuFamily, classify_gpu};

/// The kind of disk the game would run from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiskKind {
    /// A solid-state disk.
    Ssd,
    /// A spinning hard disk.
    Hdd,
}

/// The size of the main screen, in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Screen {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}

/// The parts of a computer that matter to the game. Also the shape of a correction made by the
/// player: a part that is set in a correction replaces the detected one.
///
/// # Examples
///
/// ```
/// use launcher_domain::hardware::HardwareProfile;
///
/// let detected = HardwareProfile {
///     memory_mb: Some(8192),
///     gpu_names: vec!["Intel(R) UHD Graphics 620".to_owned()],
///     ..HardwareProfile::default()
/// };
/// let correction = HardwareProfile {
///     gpu_names: vec!["NVIDIA GeForce RTX 3060".to_owned()],
///     ..HardwareProfile::default()
/// };
///
/// let effective = detected.corrected_with(&correction);
/// assert_eq!(effective.memory_mb, Some(8192));
/// assert_eq!(effective.gpu_names, ["NVIDIA GeForce RTX 3060"]);
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HardwareProfile {
    /// The name of the processor, as the system reports it.
    pub cpu_name: Option<String>,
    /// The logical cores (threads) of the processor.
    pub cpu_threads: Option<u16>,
    /// The total memory, in whole megabytes.
    pub memory_mb: Option<u32>,
    /// The names of the graphics adapters; empty when none could be read.
    pub gpu_names: Vec<String>,
    /// The kind of disk, when it is cheap to know.
    pub disk: Option<DiskKind>,
    /// The main screen, when it is cheap to know.
    pub screen: Option<Screen>,
}

impl HardwareProfile {
    /// This profile with every part that `correction` sets replaced by the corrected one.
    #[must_use]
    pub fn corrected_with(&self, correction: &Self) -> Self {
        Self {
            cpu_name: correction
                .cpu_name
                .clone()
                .or_else(|| self.cpu_name.clone()),
            cpu_threads: correction.cpu_threads.or(self.cpu_threads),
            memory_mb: correction.memory_mb.or(self.memory_mb),
            gpu_names: if correction.gpu_names.is_empty() {
                self.gpu_names.clone()
            } else {
                correction.gpu_names.clone()
            },
            disk: correction.disk.or(self.disk),
            screen: correction.screen.or(self.screen),
        }
    }

    /// Whether nothing is set.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self == &Self::default()
    }

    /// The class of the best graphics adapter the table recognises, or `None` when there is no
    /// adapter or none is in the table. A laptop with an integrated and a discrete adapter is
    /// judged by the better one.
    #[must_use]
    pub fn gpu_class(&self) -> Option<GpuClass> {
        self.gpu_names
            .iter()
            .filter_map(|name| classify_gpu(name))
            .max()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile_with_gpus(names: &[&str]) -> HardwareProfile {
        HardwareProfile {
            gpu_names: names.iter().map(|name| (*name).to_owned()).collect(),
            ..HardwareProfile::default()
        }
    }

    #[test]
    fn a_correction_replaces_only_the_parts_it_sets() {
        let detected = HardwareProfile {
            cpu_name: Some("Detected CPU".to_owned()),
            cpu_threads: Some(8),
            memory_mb: Some(16_000),
            disk: Some(DiskKind::Hdd),
            ..profile_with_gpus(&["Intel(R) UHD Graphics"])
        };
        let correction = HardwareProfile {
            memory_mb: Some(32_000),
            disk: Some(DiskKind::Ssd),
            ..HardwareProfile::default()
        };

        let effective = detected.corrected_with(&correction);

        assert_eq!(effective.memory_mb, Some(32_000));
        assert_eq!(effective.disk, Some(DiskKind::Ssd));
        assert_eq!(effective.cpu_name.as_deref(), Some("Detected CPU"));
        assert_eq!(effective.cpu_threads, Some(8));
        assert_eq!(effective.gpu_names, ["Intel(R) UHD Graphics"]);
    }

    #[test]
    fn an_empty_correction_changes_nothing() {
        let detected = profile_with_gpus(&["NVIDIA GeForce RTX 3060"]);

        assert_eq!(
            detected.corrected_with(&HardwareProfile::default()),
            detected
        );
        assert!(HardwareProfile::default().is_empty());
        assert!(!detected.is_empty());
    }

    #[test]
    fn a_laptop_is_judged_by_its_best_adapter() {
        let laptop = profile_with_gpus(&["Intel(R) UHD Graphics 620", "NVIDIA GeForce RTX 3060"]);

        assert_eq!(laptop.gpu_class(), Some(GpuClass::Mid));
    }

    #[test]
    fn an_unrecognised_adapter_gives_no_class() {
        assert_eq!(
            profile_with_gpus(&["Mystery Graphics 9000"]).gpu_class(),
            None
        );
        assert_eq!(HardwareProfile::default().gpu_class(), None);
    }
}
