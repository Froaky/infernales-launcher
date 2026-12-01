//! One row of the recommended configuration: a setting, its current value, the recommended
//! one and why.

use super::{OptionChange, OptionKey, Reason};

/// What the game stores in `maxFps` for "unlimited".
pub const UNLIMITED_FPS: u32 = 260;

/// A setting tuning can recommend a value for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Setting {
    /// The maximum memory of the game (`instance.json`).
    Memory,
    /// Extra JVM arguments (`instance.json`).
    JvmArguments,
    /// The render distance, in chunks (`options.txt`).
    RenderDistance,
    /// The frame rate limit (`options.txt`).
    MaxFps,
    /// The amount of particles (`options.txt`).
    Particles,
    /// Fast, fancy or fabulous graphics (`options.txt`).
    GraphicsMode,
    /// Performance mods. Only suggested: they are installed through the mods flow, after the
    /// player confirms.
    PerformanceMods,
}

impl Setting {
    /// Every setting, in the order the rows are shown.
    pub const ALL: [Self; 7] = [
        Self::Memory,
        Self::JvmArguments,
        Self::RenderDistance,
        Self::MaxFps,
        Self::Particles,
        Self::GraphicsMode,
        Self::PerformanceMods,
    ];

    /// The name of the setting in translation keys and in the interface contract.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Memory => "memory",
            Self::JvmArguments => "jvm_arguments",
            Self::RenderDistance => "render_distance",
            Self::MaxFps => "max_fps",
            Self::Particles => "particles",
            Self::GraphicsMode => "graphics_mode",
            Self::PerformanceMods => "performance_mods",
        }
    }

    /// The setting called `code`, or `None` when there is none.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|setting| setting.code() == code)
    }
}

/// How many particles the game shows (`particles` in `options.txt`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticlesLevel {
    /// All of them.
    All,
    /// Fewer.
    Decreased,
    /// As few as possible.
    Minimal,
}

impl ParticlesLevel {
    /// The number the game writes.
    #[must_use]
    pub const fn option_value(self) -> &'static str {
        match self {
            Self::All => "0",
            Self::Decreased => "1",
            Self::Minimal => "2",
        }
    }

    /// The level the game's number means, or `None` for anything else.
    #[must_use]
    pub fn from_option_value(value: &str) -> Option<Self> {
        match value {
            "0" => Some(Self::All),
            "1" => Some(Self::Decreased),
            "2" => Some(Self::Minimal),
            _ => None,
        }
    }
}

/// The graphics mode (`graphicsMode` in `options.txt`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphicsMode {
    /// Fast: the lightest.
    Fast,
    /// Fancy: the game's default.
    Fancy,
    /// Fabulous: the heaviest.
    Fabulous,
}

impl GraphicsMode {
    /// The number the game writes.
    #[must_use]
    pub const fn option_value(self) -> &'static str {
        match self {
            Self::Fast => "0",
            Self::Fancy => "1",
            Self::Fabulous => "2",
        }
    }

    /// The mode the game's number means, or `None` for anything else.
    #[must_use]
    pub fn from_option_value(value: &str) -> Option<Self> {
        match value {
            "0" => Some(Self::Fast),
            "1" => Some(Self::Fancy),
            "2" => Some(Self::Fabulous),
            _ => None,
        }
    }
}

/// The value of a setting, typed by what it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingValue {
    /// Megabytes of memory.
    Megabytes(u32),
    /// Chunks of render distance.
    Chunks(u32),
    /// Frames per second ([`UNLIMITED_FPS`] means unlimited).
    FramesPerSecond(u32),
    /// A particles level.
    Particles(ParticlesLevel),
    /// A graphics mode.
    Graphics(GraphicsMode),
    /// The complete list of extra JVM arguments.
    JvmArguments(Vec<String>),
    /// The recipe of mods to suggest, by identifier.
    ModRecipe(&'static str),
}

/// A recommended value for one setting, with the value it has now and the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recommendation {
    /// The setting.
    pub setting: Setting,
    /// What the instance has now, or `None` when it has no value yet (a key the game has not
    /// written) or the setting has no current value (mods).
    pub current: Option<SettingValue>,
    /// What is recommended.
    pub recommended: SettingValue,
    /// Why, as a translation key.
    pub reason: Reason,
    /// Whether it can be applied to this instance. Mods need a mod loader.
    pub is_applicable: bool,
}

impl Recommendation {
    /// Whether applying this row would change something: it is applicable and the instance does
    /// not already have the recommended value. Mods are a suggestion, so they always count.
    #[must_use]
    pub fn is_change(&self) -> bool {
        self.is_applicable
            && (matches!(self.recommended, SettingValue::ModRecipe(_))
                || self.current.as_ref() != Some(&self.recommended))
    }

    /// The line of `options.txt` this row sets, for the settings that live there.
    #[must_use]
    pub fn option_change(&self) -> Option<OptionChange> {
        let (key, value) = match (&self.setting, &self.recommended) {
            (Setting::RenderDistance, SettingValue::Chunks(chunks)) => {
                (OptionKey::RenderDistance, chunks.to_string())
            }
            (Setting::MaxFps, SettingValue::FramesPerSecond(frames)) => {
                (OptionKey::MaxFps, frames.to_string())
            }
            (Setting::Particles, SettingValue::Particles(level)) => {
                (OptionKey::Particles, level.option_value().to_owned())
            }
            (Setting::GraphicsMode, SettingValue::Graphics(mode)) => {
                (OptionKey::GraphicsMode, mode.option_value().to_owned())
            }
            _ => return None,
        };
        Some(OptionChange { key, value })
    }
}
