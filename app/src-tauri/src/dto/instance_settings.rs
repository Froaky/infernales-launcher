//! Shapes of what the player can change about an instance, and of the folders it can open.

use launcher_app::usecases::InstanceFolder;
use launcher_domain::instance::InstanceSettings;
use launcher_domain::launch::{DisplayMode, JvmArguments, Memory, Resolution};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::error::UiError;

/// How the game's window is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "mode", rename_all = "snake_case")]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub enum DisplayDto {
    /// Whatever the game chooses.
    GameDefault,
    /// A window of this size, in pixels.
    Window {
        /// Width in pixels.
        width: u32,
        /// Height in pixels.
        height: u32,
    },
    /// The whole screen.
    Fullscreen,
}

/// Everything the player can change about how an instance plays. All of it is sent together,
/// and it applies the next time the game starts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct InstanceSettingsDto {
    /// Maximum memory for the game, in megabytes.
    pub memory_mb: u32,
    /// Extra JVM arguments, one per item, as they will be passed. `-Xmx` and `-Xms` are not
    /// accepted: memory is `memory_mb`.
    pub jvm_arguments: Vec<String>,
    /// How the game's window is shown.
    pub display: DisplayDto,
}

/// A folder of an instance that can be shown in the file manager.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub enum InstanceFolderDto {
    /// The game folder: worlds, options, screenshots.
    Game,
    /// The logs of each play.
    Logs,
}

impl From<DisplayMode> for DisplayDto {
    fn from(display: DisplayMode) -> Self {
        match display {
            DisplayMode::GameDefault => Self::GameDefault,
            DisplayMode::Window(window) => Self::Window {
                width: window.width(),
                height: window.height(),
            },
            DisplayMode::Fullscreen => Self::Fullscreen,
        }
    }
}

impl TryFrom<DisplayDto> for DisplayMode {
    type Error = UiError;

    fn try_from(display: DisplayDto) -> Result<Self, UiError> {
        Ok(match display {
            DisplayDto::GameDefault => Self::GameDefault,
            DisplayDto::Window { width, height } => Self::Window(Resolution::new(width, height)?),
            DisplayDto::Fullscreen => Self::Fullscreen,
        })
    }
}

impl TryFrom<InstanceSettingsDto> for InstanceSettings {
    type Error = UiError;

    fn try_from(settings: InstanceSettingsDto) -> Result<Self, UiError> {
        Ok(Self {
            memory: Memory::with_maximum(settings.memory_mb)?,
            jvm_arguments: JvmArguments::parse(&settings.jvm_arguments)?,
            display: settings.display.try_into()?,
        })
    }
}

impl From<InstanceFolderDto> for InstanceFolder {
    fn from(folder: InstanceFolderDto) -> Self {
        match folder {
            InstanceFolderDto::Game => Self::Game,
            InstanceFolderDto::Logs => Self::Logs,
        }
    }
}
