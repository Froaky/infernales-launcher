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

/// The most graphics adapters a profile keeps.
pub const MAX_GPU_NAMES: usize = 4;
/// The longest name accepted for a processor or an adapter, in characters.
pub const MAX_NAME_LENGTH: usize = 100;
/// The most logical cores accepted: more than any computer has, but a typing mistake stands out.
pub const MAX_CPU_THREADS: u16 = 1024;
/// The range of memory accepted, in megabytes (256 MB to 4 TB).
pub const MEMORY_RANGE_MB: std::ops::RangeInclusive<u32> = 256..=4_194_304;
/// The largest side of a screen accepted, in pixels.
pub const MAX_SCREEN_SIDE: u32 = 32_768;

/// Why a profile typed by the player is not accepted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum InvalidHardware {
    /// A name has control characters or is longer than [`MAX_NAME_LENGTH`].
    #[error(
        "a hardware name is longer than {MAX_NAME_LENGTH} characters or has control characters"
    )]
    Name,
    /// More adapters than [`MAX_GPU_NAMES`].
    #[error("there are more than {MAX_GPU_NAMES} graphics adapters")]
    TooManyAdapters,
    /// The number of cores is zero or above [`MAX_CPU_THREADS`].
    #[error("the number of cores is out of range")]
    Cores,
    /// The memory is outside [`MEMORY_RANGE_MB`].
    #[error("the memory is out of range")]
    Memory,
    /// A side of the screen is zero or above [`MAX_SCREEN_SIDE`].
    #[error("the screen size is out of range")]
    Screen,
}

impl HardwareProfile {
    /// This profile with its names trimmed and the empty ones dropped, or the reason it is not
    /// acceptable. Used for what the player types in as a correction.
    ///
    /// # Errors
    /// Returns the first [`InvalidHardware`] found.
    ///
    /// # Examples
    ///
    /// ```
    /// use launcher_domain::hardware::{HardwareProfile, InvalidHardware};
    ///
    /// let typed = HardwareProfile {
    ///     gpu_names: vec!["  GeForce GTX 1060 ".to_owned(), String::new()],
    ///     ..HardwareProfile::default()
    /// };
    /// assert_eq!(typed.checked().unwrap().gpu_names, ["GeForce GTX 1060"]);
    ///
    /// let zero = HardwareProfile { cpu_threads: Some(0), ..HardwareProfile::default() };
    /// assert_eq!(zero.checked(), Err(InvalidHardware::Cores));
    /// ```
    pub fn checked(self) -> Result<Self, InvalidHardware> {
        let cpu_name = self
            .cpu_name
            .map(|name| clean_name(&name))
            .transpose()?
            .flatten();
        let mut gpu_names = Vec::new();
        for name in &self.gpu_names {
            gpu_names.extend(clean_name(name)?);
        }
        if gpu_names.len() > MAX_GPU_NAMES {
            return Err(InvalidHardware::TooManyAdapters);
        }
        if self
            .cpu_threads
            .is_some_and(|count| count == 0 || count > MAX_CPU_THREADS)
        {
            return Err(InvalidHardware::Cores);
        }
        if self
            .memory_mb
            .is_some_and(|megabytes| !MEMORY_RANGE_MB.contains(&megabytes))
        {
            return Err(InvalidHardware::Memory);
        }
        if self.screen.is_some_and(|screen| {
            !(1..=MAX_SCREEN_SIDE).contains(&screen.width)
                || !(1..=MAX_SCREEN_SIDE).contains(&screen.height)
        }) {
            return Err(InvalidHardware::Screen);
        }
        Ok(Self {
            cpu_name,
            gpu_names,
            ..self
        })
    }
}

/// The trimmed name, or `None` when nothing is left of it.
fn clean_name(name: &str) -> Result<Option<String>, InvalidHardware> {
    let name = name.trim();
    if name.chars().any(char::is_control) || name.chars().count() > MAX_NAME_LENGTH {
        return Err(InvalidHardware::Name);
    }
    Ok((!name.is_empty()).then(|| name.to_owned()))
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

    #[test]
    fn a_typed_profile_is_checked_before_it_is_kept() {
        let with = |change: fn(&mut HardwareProfile)| {
            let mut profile = HardwareProfile::default();
            change(&mut profile);
            profile.checked()
        };

        assert_eq!(
            with(|p| p.cpu_name = Some(
                "a
b"
                .to_owned()
            )),
            Err(InvalidHardware::Name)
        );
        assert_eq!(
            with(|p| p.gpu_names = vec!["x".repeat(MAX_NAME_LENGTH + 1)]),
            Err(InvalidHardware::Name)
        );
        assert_eq!(
            with(|p| p.gpu_names = vec!["a".to_owned(); MAX_GPU_NAMES + 1]),
            Err(InvalidHardware::TooManyAdapters)
        );
        assert_eq!(
            with(|p| p.cpu_threads = Some(0)),
            Err(InvalidHardware::Cores)
        );
        assert_eq!(
            with(|p| p.memory_mb = Some(1)),
            Err(InvalidHardware::Memory)
        );
        assert_eq!(
            with(|p| p.screen = Some(Screen {
                width: 0,
                height: 1080
            })),
            Err(InvalidHardware::Screen)
        );
        assert_eq!(with(|_| {}), Ok(HardwareProfile::default()));
    }
}
