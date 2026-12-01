//! Shapes of "My PC": the detected hardware, the class of the computer, the recommended
//! configuration of an instance and what applying it did.

use std::collections::BTreeMap;

use launcher_app::ports::TuningBackup;
use launcher_app::usecases::{HardwareReport, TuningApplied, TuningReport};
use launcher_domain::hardware::{DiskKind, HardwareProfile, Screen};
use launcher_domain::tuning::{
    GraphicsMode, ParticlesLevel, PcAssessment, PcTier, Reason, Recommendation, Setting,
    SettingValue, TierFactor, TierSubject,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// The kind of disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub enum DiskKindDto {
    /// A solid-state disk.
    Ssd,
    /// A spinning hard disk.
    Hdd,
}

/// The size of the main screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct ScreenDto {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}

/// The parts of a computer. Every part is optional (`null`, or an empty list of adapters, when it
/// is unknown). It is also what the player sends to correct the detection: the parts that are
/// set replace the detected ones, and sending everything empty clears the corrections.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct HardwareDto {
    /// The name of the processor.
    pub cpu_name: Option<String>,
    /// The logical cores of the processor.
    pub cpu_threads: Option<u16>,
    /// The total memory in megabytes.
    pub memory_mb: Option<u32>,
    /// The graphics adapters.
    pub gpu_names: Vec<String>,
    /// The kind of disk, when known.
    pub disk: Option<DiskKindDto>,
    /// The main screen, when known.
    pub screen: Option<ScreenDto>,
}

/// What is known about the computer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct HardwareReportDto {
    /// What was read from the computer.
    pub detected: HardwareDto,
    /// What the player corrected by hand; only the corrected parts are set.
    pub corrections: HardwareDto,
    /// The detected parts with the corrections on top: what the rules use.
    pub effective: HardwareDto,
}

/// The class of a computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub enum PcTierDto {
    /// Lowest settings.
    Basic,
    /// Mainstream settings.
    Medium,
    /// Generous settings.
    High,
}

/// A translation key with the values that fill its placeholders (same shape as `UiError`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct ReasonDto {
    /// The translation key, such as `tuning.reason.memory.medium`.
    pub key: String,
    /// The values of the placeholders.
    pub params: BTreeMap<String, String>,
}

/// The part of the computer a factor is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub enum TierSubjectDto {
    /// The graphics adapter.
    Gpu,
    /// The memory.
    Memory,
    /// The cores of the processor.
    Cores,
}

/// One line of the explanation of the class of the computer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct TierFactorDto {
    /// The part.
    pub subject: TierSubjectDto,
    /// The highest class this part allows.
    pub allows_up_to: PcTierDto,
    /// The explanation, as a translation key.
    pub reason: ReasonDto,
}

/// A setting a recommendation can be about. Also what the interface sends to say which rows
/// it ticked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub enum SettingDto {
    /// The maximum memory of the game.
    Memory,
    /// The extra JVM arguments.
    JvmArguments,
    /// The render distance, in chunks.
    RenderDistance,
    /// The frame rate limit.
    MaxFps,
    /// The amount of particles.
    Particles,
    /// Fast, fancy or fabulous graphics.
    GraphicsMode,
    /// The performance mods (offered, never installed by applying).
    PerformanceMods,
}

/// How many particles the game shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub enum ParticlesDto {
    /// All of them.
    All,
    /// Fewer.
    Decreased,
    /// As few as possible.
    Minimal,
}

/// The graphics mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub enum GraphicsDto {
    /// The lightest.
    Fast,
    /// The game's default.
    Fancy,
    /// The heaviest.
    Fabulous,
}

/// The value of a setting. `kind` says what it is and `value` carries it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub enum SettingValueDto {
    /// Megabytes of memory.
    Megabytes(u32),
    /// Chunks of render distance.
    Chunks(u32),
    /// Frames per second; 260 means unlimited.
    FramesPerSecond(u32),
    /// A particles level.
    Particles(ParticlesDto),
    /// A graphics mode.
    Graphics(GraphicsDto),
    /// The complete list of extra JVM arguments.
    JvmArguments(Vec<String>),
    /// The identifier of the recipe of mods to offer.
    ModRecipe(String),
}

/// One row of the recommended configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct RecommendationDto {
    /// The setting.
    pub setting: SettingDto,
    /// What the instance has now; `null` when it has no value yet (the game has not written it)
    /// or the row is about mods.
    pub current: Option<SettingValueDto>,
    /// What is recommended.
    pub recommended: SettingValueDto,
    /// Why, as a translation key.
    pub reason: ReasonDto,
    /// Whether the row can be applied to this instance (mods need a mod loader).
    pub is_applicable: bool,
    /// Whether applying it would change something: it is applicable and not already the value.
    /// A row where this is `false` should be shown unticked and disabled.
    pub is_change: bool,
}

/// The copy "undo" goes back to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct TuningBackupDto {
    /// When it was taken, in seconds since the Unix epoch.
    #[ts(type = "number")]
    pub taken_at: u64,
}

/// The recommended configuration of one instance on this computer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct TuningReportDto {
    /// The computer the plan is for (detected parts with the corrections).
    pub hardware: HardwareDto,
    /// The class of the computer.
    pub tier: PcTierDto,
    /// One explanation line per part of the computer.
    pub factors: Vec<TierFactorDto>,
    /// The rows, in the order they are shown.
    pub recommendations: Vec<RecommendationDto>,
    /// The copy "Deshacer" would restore; `null` when there is none (disable the button).
    pub last_backup: Option<TuningBackupDto>,
}

/// What applying the ticked rows did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct TuningAppliedDto {
    /// The settings that were written. Empty when every ticked row already had its value.
    pub settings: Vec<SettingDto>,
    /// The copy taken before writing; `null` when nothing was written.
    pub backup: Option<TuningBackupDto>,
    /// The recipe of mods the player ticked, to offer through `plan_mod_install` and
    /// `install_mods` (nothing was installed); `null` when the mods row was not ticked.
    pub mod_recipe: Option<String>,
}

impl From<DiskKind> for DiskKindDto {
    fn from(disk: DiskKind) -> Self {
        match disk {
            DiskKind::Ssd => Self::Ssd,
            DiskKind::Hdd => Self::Hdd,
        }
    }
}

impl From<DiskKindDto> for DiskKind {
    fn from(disk: DiskKindDto) -> Self {
        match disk {
            DiskKindDto::Ssd => Self::Ssd,
            DiskKindDto::Hdd => Self::Hdd,
        }
    }
}

impl From<&HardwareProfile> for HardwareDto {
    fn from(profile: &HardwareProfile) -> Self {
        Self {
            cpu_name: profile.cpu_name.clone(),
            cpu_threads: profile.cpu_threads,
            memory_mb: profile.memory_mb,
            gpu_names: profile.gpu_names.clone(),
            disk: profile.disk.map(DiskKindDto::from),
            screen: profile.screen.map(|screen| ScreenDto {
                width: screen.width,
                height: screen.height,
            }),
        }
    }
}

impl From<HardwareDto> for HardwareProfile {
    fn from(dto: HardwareDto) -> Self {
        Self {
            cpu_name: dto.cpu_name,
            cpu_threads: dto.cpu_threads,
            memory_mb: dto.memory_mb,
            gpu_names: dto.gpu_names,
            disk: dto.disk.map(DiskKind::from),
            screen: dto.screen.map(|screen| Screen {
                width: screen.width,
                height: screen.height,
            }),
        }
    }
}

impl From<&HardwareReport> for HardwareReportDto {
    fn from(report: &HardwareReport) -> Self {
        Self {
            detected: (&report.detected).into(),
            corrections: (&report.corrections).into(),
            effective: (&report.effective).into(),
        }
    }
}

impl From<PcTier> for PcTierDto {
    fn from(tier: PcTier) -> Self {
        match tier {
            PcTier::Basic => Self::Basic,
            PcTier::Medium => Self::Medium,
            PcTier::High => Self::High,
        }
    }
}

impl From<&Reason> for ReasonDto {
    fn from(reason: &Reason) -> Self {
        Self {
            key: reason.key.to_owned(),
            params: reason
                .params
                .iter()
                .map(|(name, value)| ((*name).to_owned(), value.clone()))
                .collect(),
        }
    }
}

impl From<&TierFactor> for TierFactorDto {
    fn from(factor: &TierFactor) -> Self {
        Self {
            subject: match factor.subject {
                TierSubject::Gpu => TierSubjectDto::Gpu,
                TierSubject::Memory => TierSubjectDto::Memory,
                TierSubject::Cores => TierSubjectDto::Cores,
            },
            allows_up_to: factor.allows_up_to.into(),
            reason: (&factor.reason).into(),
        }
    }
}

impl From<Setting> for SettingDto {
    fn from(setting: Setting) -> Self {
        match setting {
            Setting::Memory => Self::Memory,
            Setting::JvmArguments => Self::JvmArguments,
            Setting::RenderDistance => Self::RenderDistance,
            Setting::MaxFps => Self::MaxFps,
            Setting::Particles => Self::Particles,
            Setting::GraphicsMode => Self::GraphicsMode,
            Setting::PerformanceMods => Self::PerformanceMods,
        }
    }
}

impl From<SettingDto> for Setting {
    fn from(setting: SettingDto) -> Self {
        match setting {
            SettingDto::Memory => Self::Memory,
            SettingDto::JvmArguments => Self::JvmArguments,
            SettingDto::RenderDistance => Self::RenderDistance,
            SettingDto::MaxFps => Self::MaxFps,
            SettingDto::Particles => Self::Particles,
            SettingDto::GraphicsMode => Self::GraphicsMode,
            SettingDto::PerformanceMods => Self::PerformanceMods,
        }
    }
}

impl From<&SettingValue> for SettingValueDto {
    fn from(value: &SettingValue) -> Self {
        match value {
            SettingValue::Megabytes(megabytes) => Self::Megabytes(*megabytes),
            SettingValue::Chunks(chunks) => Self::Chunks(*chunks),
            SettingValue::FramesPerSecond(frames) => Self::FramesPerSecond(*frames),
            SettingValue::Particles(level) => Self::Particles(match level {
                ParticlesLevel::All => ParticlesDto::All,
                ParticlesLevel::Decreased => ParticlesDto::Decreased,
                ParticlesLevel::Minimal => ParticlesDto::Minimal,
            }),
            SettingValue::Graphics(mode) => Self::Graphics(match mode {
                GraphicsMode::Fast => GraphicsDto::Fast,
                GraphicsMode::Fancy => GraphicsDto::Fancy,
                GraphicsMode::Fabulous => GraphicsDto::Fabulous,
            }),
            SettingValue::JvmArguments(arguments) => Self::JvmArguments(arguments.clone()),
            SettingValue::ModRecipe(recipe) => Self::ModRecipe((*recipe).to_owned()),
        }
    }
}

impl From<&Recommendation> for RecommendationDto {
    fn from(row: &Recommendation) -> Self {
        Self {
            setting: row.setting.into(),
            current: row.current.as_ref().map(SettingValueDto::from),
            recommended: (&row.recommended).into(),
            reason: (&row.reason).into(),
            is_applicable: row.is_applicable,
            is_change: row.is_change(),
        }
    }
}

impl From<TuningBackup> for TuningBackupDto {
    fn from(backup: TuningBackup) -> Self {
        Self {
            taken_at: backup.taken_at.unix_seconds(),
        }
    }
}

impl From<&TuningReport> for TuningReportDto {
    fn from(report: &TuningReport) -> Self {
        let PcAssessment { tier, factors } = &report.plan.assessment;
        Self {
            hardware: (&report.hardware).into(),
            tier: (*tier).into(),
            factors: factors.iter().map(TierFactorDto::from).collect(),
            recommendations: report
                .plan
                .recommendations
                .iter()
                .map(RecommendationDto::from)
                .collect(),
            last_backup: report.last_backup.map(TuningBackupDto::from),
        }
    }
}

impl From<&TuningApplied> for TuningAppliedDto {
    fn from(applied: &TuningApplied) -> Self {
        Self {
            settings: applied
                .settings
                .iter()
                .copied()
                .map(SettingDto::from)
                .collect(),
            backup: applied.backup.map(TuningBackupDto::from),
            mod_recipe: applied.mod_recipe.map(str::to_owned),
        }
    }
}

#[cfg(test)]
#[path = "tuning_tests.rs"]
mod tests;
