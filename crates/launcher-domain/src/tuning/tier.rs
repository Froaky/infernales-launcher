//! The class of a computer: basic, medium or high, and why.

use super::Reason;
use crate::hardware::{GpuClass, HardwareProfile, classify_gpu};

/// Below this much memory the computer is basic (a 4 GB computer reports a little less than 4096).
pub const BASIC_BELOW_MEMORY_MB: u32 = 6 * 1024;
/// Below this much memory the computer is at most medium. 11 GB and not 12: a computer with
/// 12 GB reports less once the integrated graphics have taken their share.
pub const MEDIUM_BELOW_MEMORY_MB: u32 = 11 * 1024;
/// Below this many logical cores the computer is basic.
pub const BASIC_BELOW_THREADS: u16 = 4;
/// Below this many logical cores the computer is at most medium.
pub const MEDIUM_BELOW_THREADS: u16 = 8;
const MEGABYTES_PER_GIGABYTE: u32 = 1024;

/// How demanding a game configuration the computer can carry.
///
/// The order is the order of strength: `Basic < Medium < High`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PcTier {
    /// Lowest settings, to keep the game smooth.
    Basic,
    /// Mainstream settings.
    Medium,
    /// Generous settings.
    High,
}

impl PcTier {
    /// The name of the tier in translation keys and in the interface contract.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Basic => "basic",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }
}

/// The part of the computer a factor is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TierSubject {
    /// The graphics adapter.
    Gpu,
    /// The memory.
    Memory,
    /// The cores of the processor.
    Cores,
}

/// What one part of the computer says about its class.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TierFactor {
    /// The part.
    pub subject: TierSubject,
    /// The highest tier this part allows. A part that could not be read does not limit
    /// ([`PcTier::High`]), except the graphics adapter, which then counts as basic.
    pub allows_up_to: PcTier,
    /// One line of explanation, as a translation key.
    pub reason: Reason,
}

/// The class of a computer with the reasons that led to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PcAssessment {
    /// The class: the weakest tier any factor allows.
    pub tier: PcTier,
    /// One factor per part, always graphics, memory and cores in that order.
    pub factors: Vec<TierFactor>,
}

/// Rates `profile`.
///
/// # Examples
///
/// ```
/// use launcher_domain::hardware::HardwareProfile;
/// use launcher_domain::tuning::{PcTier, assess};
///
/// let gaming = HardwareProfile {
///     cpu_threads: Some(16),
///     memory_mb: Some(32_000),
///     gpu_names: vec!["NVIDIA GeForce RTX 4080".to_owned()],
///     ..HardwareProfile::default()
/// };
/// assert_eq!(assess(&gaming).tier, PcTier::High);
/// // Nothing is known: be conservative.
/// assert_eq!(assess(&HardwareProfile::default()).tier, PcTier::Basic);
/// ```
#[must_use]
pub fn assess(profile: &HardwareProfile) -> PcAssessment {
    let factors = vec![
        gpu_factor(profile),
        memory_factor(profile.memory_mb),
        cores_factor(profile.cpu_threads),
    ];
    let tier = factors
        .iter()
        .map(|factor| factor.allows_up_to)
        .min()
        .unwrap_or(PcTier::Basic);
    PcAssessment { tier, factors }
}

fn gpu_factor(profile: &HardwareProfile) -> TierFactor {
    let (allows_up_to, reason) = match best_adapter(profile) {
        None => (PcTier::Basic, Reason::new("tuning.tier.gpu_unknown")),
        Some((name, None)) => (
            PcTier::Basic,
            Reason::new("tuning.tier.gpu_unrecognised").with("gpu", name.to_owned()),
        ),
        Some((name, Some(class))) => {
            let (tier, key) = match class {
                GpuClass::Integrated => (PcTier::Basic, "tuning.tier.gpu_integrated"),
                GpuClass::Basic => (PcTier::Basic, "tuning.tier.gpu_basic"),
                GpuClass::Mid => (PcTier::Medium, "tuning.tier.gpu_mid"),
                GpuClass::High => (PcTier::High, "tuning.tier.gpu_high"),
            };
            (tier, Reason::new(key).with("gpu", name.to_owned()))
        }
    };
    TierFactor {
        subject: TierSubject::Gpu,
        allows_up_to,
        reason,
    }
}

/// The adapter that decides: the best recognised one, or one of the unrecognised ones.
fn best_adapter(profile: &HardwareProfile) -> Option<(&str, Option<GpuClass>)> {
    profile
        .gpu_names
        .iter()
        .map(|name| (name.as_str(), classify_gpu(name)))
        .max_by_key(|(_, class)| *class)
}

fn memory_factor(memory_mb: Option<u32>) -> TierFactor {
    let (allows_up_to, reason) = match memory_mb {
        None => (PcTier::High, Reason::new("tuning.tier.memory_unknown")),
        Some(megabytes) => {
            let (tier, key) = if megabytes < BASIC_BELOW_MEMORY_MB {
                (PcTier::Basic, "tuning.tier.memory_low")
            } else if megabytes < MEDIUM_BELOW_MEMORY_MB {
                (PcTier::Medium, "tuning.tier.memory_medium")
            } else {
                (PcTier::High, "tuning.tier.memory_high")
            };
            (
                tier,
                Reason::new(key).with("memory_gb", gigabytes(megabytes).to_string()),
            )
        }
    };
    TierFactor {
        subject: TierSubject::Memory,
        allows_up_to,
        reason,
    }
}

fn cores_factor(threads: Option<u16>) -> TierFactor {
    let (allows_up_to, reason) = match threads {
        None => (PcTier::High, Reason::new("tuning.tier.cores_unknown")),
        Some(count) => {
            let (tier, key) = if count < BASIC_BELOW_THREADS {
                (PcTier::Basic, "tuning.tier.cores_low")
            } else if count < MEDIUM_BELOW_THREADS {
                (PcTier::Medium, "tuning.tier.cores_medium")
            } else {
                (PcTier::High, "tuning.tier.cores_high")
            };
            (tier, Reason::new(key).with("threads", count.to_string()))
        }
    };
    TierFactor {
        subject: TierSubject::Cores,
        allows_up_to,
        reason,
    }
}

/// Whole gigabytes, rounded to the nearest: 8 GB computers report a little under 8192.
pub(super) fn gigabytes(megabytes: u32) -> u32 {
    megabytes.saturating_add(MEGABYTES_PER_GIGABYTE / 2) / MEGABYTES_PER_GIGABYTE
}
