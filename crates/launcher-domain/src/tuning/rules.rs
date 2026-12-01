//! The rule of each setting: from the class of the computer to a recommended value and a reason.
//!
//! One function per setting, each reading the table of its own values. Changing what a class
//! gets is changing one `match` here.

use super::jvm_flags::with_recommended_flags;
use super::tier::gigabytes;
use super::{GraphicsMode, ParticlesLevel, PcTier, Reason, Setting, SettingValue, UNLIMITED_FPS};
use crate::hardware::HardwareProfile;
use crate::launch::{JvmArguments, MemoryAdvice};

/// The recipe of performance mods the suggestion points at (`recipes/smooth-performance.json`).
pub const PERFORMANCE_RECIPE: &str = "smooth-performance";

/// What a rule decided: the recommended value and why.
pub(super) type Decision = (SettingValue, Reason);

fn reason_for(setting: Setting, tier: PcTier) -> Reason {
    Reason::new(match (setting, tier) {
        (Setting::RenderDistance, PcTier::Basic) => "tuning.reason.render_distance.basic",
        (Setting::RenderDistance, PcTier::Medium) => "tuning.reason.render_distance.medium",
        (Setting::RenderDistance, PcTier::High) => "tuning.reason.render_distance.high",
        (Setting::MaxFps, PcTier::Basic) => "tuning.reason.max_fps.basic",
        (Setting::MaxFps, PcTier::Medium) => "tuning.reason.max_fps.medium",
        (Setting::MaxFps, PcTier::High) => "tuning.reason.max_fps.high",
        (Setting::Particles, PcTier::Basic) => "tuning.reason.particles.basic",
        (Setting::Particles, _) => "tuning.reason.particles.all",
        (Setting::GraphicsMode, PcTier::Basic) => "tuning.reason.graphics_mode.basic",
        (Setting::GraphicsMode, _) => "tuning.reason.graphics_mode.fancy",
        (_, PcTier::Basic) => "tuning.reason.performance_mods.basic",
        (_, PcTier::Medium) => "tuning.reason.performance_mods.medium",
        (_, PcTier::High) => "tuning.reason.performance_mods.high",
    })
}

/// The memory for the game: what the class asks for, but never more than the advice for the
/// computer's memory (half of it, up to 8 GB) and never a guess when the memory is unknown.
pub(super) fn memory(tier: PcTier, hardware: &HardwareProfile) -> Decision {
    let wanted = match tier {
        PcTier::Basic => 2048,
        PcTier::Medium => 4096,
        PcTier::High => 6144,
    };
    let advice = MemoryAdvice::for_total(hardware.memory_mb);
    let megabytes = wanted.min(advice.recommended_mb());
    let reason = match hardware.memory_mb {
        None => Reason::new("tuning.reason.memory.unknown_ram"),
        Some(total) if megabytes < wanted => Reason::new("tuning.reason.memory.limited_by_ram")
            .with("memory_gb", gigabytes(total).to_string()),
        Some(_) => Reason::new(match tier {
            PcTier::Basic => "tuning.reason.memory.basic",
            PcTier::Medium => "tuning.reason.memory.medium",
            PcTier::High => "tuning.reason.memory.high",
        }),
    };
    (SettingValue::Megabytes(megabytes), reason)
}

/// The extra JVM arguments: the player's own plus the recommended collector flags.
pub(super) fn jvm_arguments(current: &JvmArguments) -> Decision {
    (
        SettingValue::JvmArguments(with_recommended_flags(current)),
        Reason::new("tuning.reason.jvm_arguments.collector"),
    )
}

/// The render distance in chunks: 8, 12 (the game's default) or 16.
pub(super) fn render_distance(tier: PcTier) -> Decision {
    let chunks = match tier {
        PcTier::Basic => 8,
        PcTier::Medium => 12,
        PcTier::High => 16,
    };
    (
        SettingValue::Chunks(chunks),
        reason_for(Setting::RenderDistance, tier),
    )
}

/// The frame rate limit: 60, 120, or none.
pub(super) fn max_fps(tier: PcTier) -> Decision {
    let frames = match tier {
        PcTier::Basic => 60,
        PcTier::Medium => 120,
        PcTier::High => UNLIMITED_FPS,
    };
    (
        SettingValue::FramesPerSecond(frames),
        reason_for(Setting::MaxFps, tier),
    )
}

/// Fewer particles only on a basic computer.
pub(super) fn particles(tier: PcTier) -> Decision {
    let level = match tier {
        PcTier::Basic => ParticlesLevel::Decreased,
        PcTier::Medium | PcTier::High => ParticlesLevel::All,
    };
    (
        SettingValue::Particles(level),
        reason_for(Setting::Particles, tier),
    )
}

/// Fast graphics on a basic computer, fancy on the others (fabulous costs too much for the gain).
pub(super) fn graphics_mode(tier: PcTier) -> Decision {
    let mode = match tier {
        PcTier::Basic => GraphicsMode::Fast,
        PcTier::Medium | PcTier::High => GraphicsMode::Fancy,
    };
    (
        SettingValue::Graphics(mode),
        reason_for(Setting::GraphicsMode, tier),
    )
}

/// The recipe of performance mods; the reason says how much they matter for this class.
pub(super) fn performance_mods(tier: PcTier) -> Decision {
    (
        SettingValue::ModRecipe(PERFORMANCE_RECIPE),
        reason_for(Setting::PerformanceMods, tier),
    )
}
