//! The plan: one recommendation per setting for one instance of one computer.

use super::recommendation::{GraphicsMode, ParticlesLevel};
use super::rules::{self, Decision};
use super::{
    GameOptions, OptionKey, PcAssessment, PcTier, Recommendation, Setting, SettingValue, assess,
};
use crate::hardware::HardwareProfile;
use crate::launch::{JvmArguments, Memory};
use crate::loader::LoaderKind;

/// What the instance has now: the part of `instance.json` and of `options.txt` that tuning looks
/// at.
#[derive(Debug, Clone, Copy)]
pub struct CurrentSettings<'a> {
    /// The memory of the instance.
    pub memory: Memory,
    /// The extra JVM arguments of the instance.
    pub jvm_arguments: &'a JvmArguments,
    /// The values in `options.txt`; empty before the game wrote the file.
    pub options: &'a GameOptions,
    /// The loader of the instance, which decides whether mods can be suggested.
    pub loader: LoaderKind,
}

/// The class of the computer and the rows recommended for an instance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TuningPlan {
    /// The class of the computer and why.
    pub assessment: PcAssessment,
    /// The rows, in the order of [`Setting::ALL`]. A setting whose current value cannot be read
    /// safely (an `options.txt` value in a format this launcher does not know) has no row.
    pub recommendations: Vec<Recommendation>,
}

impl TuningPlan {
    /// The row of `setting`, if the plan has one.
    #[must_use]
    pub fn recommendation(&self, setting: Setting) -> Option<&Recommendation> {
        self.recommendations
            .iter()
            .find(|row| row.setting == setting)
    }
}

/// The plan for `current` on the computer `hardware`.
///
/// # Examples
///
/// ```
/// use launcher_domain::hardware::HardwareProfile;
/// use launcher_domain::launch::{JvmArguments, Memory};
/// use launcher_domain::loader::LoaderKind;
/// use launcher_domain::tuning::{CurrentSettings, GameOptions, PcTier, Setting, build_plan};
///
/// let current = CurrentSettings {
///     memory: Memory::default(),
///     jvm_arguments: &JvmArguments::default(),
///     options: &GameOptions::default(),
///     loader: LoaderKind::Vanilla,
/// };
/// let plan = build_plan(&HardwareProfile::default(), &current);
///
/// assert_eq!(plan.assessment.tier, PcTier::Basic);
/// assert!(plan.recommendation(Setting::RenderDistance).is_some());
/// ```
#[must_use]
pub fn build_plan(hardware: &HardwareProfile, current: &CurrentSettings<'_>) -> TuningPlan {
    let assessment = assess(hardware);
    let tier = assessment.tier;
    let options = current.options;
    let recommendations = [
        Some(memory_row(tier, hardware, current)),
        Some(jvm_row(current)),
        option_row(
            options,
            Setting::RenderDistance,
            rules::render_distance(tier),
        ),
        option_row(options, Setting::MaxFps, rules::max_fps(tier)),
        option_row(options, Setting::Particles, rules::particles(tier)),
        option_row(options, Setting::GraphicsMode, rules::graphics_mode(tier)),
        Some(mods_row(tier, current.loader)),
    ]
    .into_iter()
    .flatten()
    .collect();
    TuningPlan {
        assessment,
        recommendations,
    }
}

fn memory_row(
    tier: PcTier,
    hardware: &HardwareProfile,
    current: &CurrentSettings<'_>,
) -> Recommendation {
    let now = SettingValue::Megabytes(current.memory.maximum_mb());
    row(Setting::Memory, Some(now), rules::memory(tier, hardware))
}

fn jvm_row(current: &CurrentSettings<'_>) -> Recommendation {
    let now = SettingValue::JvmArguments(current.jvm_arguments.as_slice().to_vec());
    row(
        Setting::JvmArguments,
        Some(now),
        rules::jvm_arguments(current.jvm_arguments),
    )
}

fn mods_row(tier: PcTier, loader: LoaderKind) -> Recommendation {
    Recommendation {
        is_applicable: loader != LoaderKind::Vanilla,
        ..row(
            Setting::PerformanceMods,
            None,
            rules::performance_mods(tier),
        )
    }
}

fn row(setting: Setting, current: Option<SettingValue>, decision: Decision) -> Recommendation {
    let (recommended, reason) = decision;
    Recommendation {
        setting,
        current,
        recommended,
        reason,
        is_applicable: true,
    }
}

/// The row of a setting that lives in `options.txt`. It has no current value before the game
/// wrote the key, and no row at all when the key holds something this launcher does not
/// understand: writing a number over, say, a name would break the file for the game.
fn option_row(
    options: &GameOptions,
    setting: Setting,
    decision: Decision,
) -> Option<Recommendation> {
    let current = match options.get(option_key(setting)?) {
        None => None,
        Some(text) => Some(parse_current(setting, text)?),
    };
    Some(row(setting, current, decision))
}

fn option_key(setting: Setting) -> Option<OptionKey> {
    match setting {
        Setting::RenderDistance => Some(OptionKey::RenderDistance),
        Setting::MaxFps => Some(OptionKey::MaxFps),
        Setting::Particles => Some(OptionKey::Particles),
        Setting::GraphicsMode => Some(OptionKey::GraphicsMode),
        Setting::Memory | Setting::JvmArguments | Setting::PerformanceMods => None,
    }
}

fn parse_current(setting: Setting, text: &str) -> Option<SettingValue> {
    match setting {
        Setting::RenderDistance => text.parse().ok().map(SettingValue::Chunks),
        Setting::MaxFps => text.parse().ok().map(SettingValue::FramesPerSecond),
        Setting::Particles => ParticlesLevel::from_option_value(text).map(SettingValue::Particles),
        Setting::GraphicsMode => GraphicsMode::from_option_value(text).map(SettingValue::Graphics),
        Setting::Memory | Setting::JvmArguments | Setting::PerformanceMods => None,
    }
}
