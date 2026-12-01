//! Shapes of instances as the UI sees them.

use launcher_app::ports::InstanceEntry;
use launcher_app::usecases::LoaderOption;
use launcher_domain::instance::{Instance, InstanceName, Loader, Timestamp};
use launcher_domain::launch::{JvmArguments, Memory, MemoryAdvice, Resolution};
use launcher_domain::loader::{LoaderKind, LoaderWish};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::DisplayDto;
use crate::error::UiError;

/// The mod loader of an instance, or the one the player asks for in a new instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub enum LoaderDto {
    /// Minecraft without mods.
    Vanilla,
    /// Minecraft with the Fabric mod loader.
    Fabric,
}

/// The loader the player asks for in a new instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub enum LoaderChoiceDto {
    /// Minecraft without mods.
    Vanilla,
    /// Minecraft with the Fabric mod loader.
    Fabric,
    /// With mods, and the launcher picks the loader that works with the version.
    Auto,
}

/// A mod loader that supports a Minecraft version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct LoaderOptionDto {
    /// Which loader.
    pub loader: LoaderDto,
    /// The newest stable build of it for the version, such as `0.20.1`.
    pub recommended_version: String,
}

impl From<LoaderChoiceDto> for LoaderWish {
    fn from(choice: LoaderChoiceDto) -> Self {
        match choice {
            LoaderChoiceDto::Vanilla => Self::Specific(LoaderKind::Vanilla),
            LoaderChoiceDto::Fabric => Self::Specific(LoaderKind::Fabric),
            LoaderChoiceDto::Auto => Self::Mods,
        }
    }
}

impl From<LoaderOption> for LoaderOptionDto {
    fn from(option: LoaderOption) -> Self {
        Self {
            loader: option.kind.into(),
            recommended_version: option.recommended.to_string(),
        }
    }
}

impl From<LoaderKind> for LoaderDto {
    fn from(kind: LoaderKind) -> Self {
        match kind {
            LoaderKind::Vanilla => Self::Vanilla,
            LoaderKind::Fabric => Self::Fabric,
        }
    }
}

/// One instance: an isolated game folder tied to a Minecraft version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct InstanceDto {
    /// Stable identifier: 16 lowercase hexadecimal digits. It names the folder on disk.
    pub id: String,
    /// Name chosen by the player. Not unique; it is only a label.
    pub name: String,
    /// Minecraft version, such as `1.21.4`.
    pub version: String,
    /// Mod loader.
    pub loader: LoaderDto,
    /// The build of the loader the instance plays with, such as `0.20.1`; `null` without
    /// a loader.
    pub loader_version: Option<String>,
    /// Maximum memory for the game, in megabytes.
    pub memory_mb: u32,
    /// Extra JVM arguments, one per item, after the memory ones.
    pub jvm_arguments: Vec<String>,
    /// How the game's window is shown.
    pub display: DisplayDto,
    /// When it was created, in seconds since the Unix epoch.
    #[ts(type = "number")]
    pub created_at: u64,
    /// When it was last played, in seconds since the Unix epoch; `null` if never.
    #[ts(type = "number | null")]
    pub last_played: Option<u64>,
}

/// One entry of the instance list. A damaged instance is listed too, so it can be deleted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "status", rename_all = "snake_case")]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub enum InstanceEntryDto {
    /// A readable instance.
    Ok {
        /// The instance.
        instance: InstanceDto,
    },
    /// An instance whose `instance.json` is missing, corrupt or from an unknown schema.
    Broken {
        /// Identifier (the folder name).
        id: String,
        /// Why it cannot be read.
        error: UiError,
    },
}

/// What the player fills in to create an instance.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct NewInstanceDto {
    /// Name for the instance (1 to 32 characters, see the README of `src-tauri`).
    pub name: String,
    /// Minecraft version, such as `1.21.4`.
    pub version: String,
    /// The mod loader to create it with. The newest stable build of the loader for the version
    /// is chosen, which needs the network. `auto` lets the launcher pick the loader.
    pub loader: LoaderChoiceDto,
    /// Maximum memory in megabytes; the one recommended for this computer when `null`
    /// (`recommended_memory_mb` of the limits).
    pub memory_mb: Option<u32>,
}

/// Limits the UI shows next to the memory and name inputs. They come from the core rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct InstanceLimitsDto {
    /// Memory used when the player does not choose one, in megabytes. The same as
    /// `recommended_memory_mb`.
    pub default_memory_mb: u32,
    /// Smallest accepted maximum memory, in megabytes.
    pub min_memory_mb: u32,
    /// Largest accepted maximum memory, in megabytes: three quarters of the memory of this
    /// computer, or 65536 when it could not be read.
    pub max_memory_mb: u32,
    /// The memory of this computer in megabytes, or `null` when it could not be read.
    pub total_memory_mb: Option<u32>,
    /// The memory suggested for this computer, in megabytes.
    pub recommended_memory_mb: u32,
    /// Longest accepted instance name, in characters.
    pub max_name_length: u32,
    /// Most extra JVM arguments an instance accepts.
    pub max_jvm_arguments: u32,
    /// Longest accepted JVM argument, in characters.
    pub max_jvm_argument_length: u32,
    /// Smallest accepted side of the game window, in pixels.
    pub min_window_side: u32,
    /// Largest accepted side of the game window, in pixels.
    pub max_window_side: u32,
}

impl From<&Loader> for LoaderDto {
    fn from(loader: &Loader) -> Self {
        match loader {
            Loader::Vanilla => Self::Vanilla,
            Loader::Fabric { .. } => Self::Fabric,
        }
    }
}

impl From<Instance> for InstanceDto {
    fn from(instance: Instance) -> Self {
        Self {
            id: instance.id.to_string(),
            name: instance.name.as_str().to_owned(),
            version: instance.version.as_str().to_owned(),
            loader: (&instance.loader).into(),
            loader_version: match &instance.loader {
                Loader::Vanilla => None,
                Loader::Fabric { loader_version } => Some(loader_version.to_string()),
            },
            memory_mb: instance.memory.maximum_mb(),
            jvm_arguments: instance.jvm_arguments.as_slice().to_vec(),
            display: instance.display.into(),
            created_at: instance.created_at.unix_seconds(),
            last_played: instance.last_played.map(Timestamp::unix_seconds),
        }
    }
}

impl From<InstanceEntry> for InstanceEntryDto {
    fn from(entry: InstanceEntry) -> Self {
        match entry {
            InstanceEntry::Readable(instance) => Self::Ok {
                instance: instance.into(),
            },
            InstanceEntry::Broken { id, problem } => Self::Broken {
                id: id.to_string(),
                error: problem.into(),
            },
        }
    }
}

impl InstanceLimitsDto {
    /// The limits the core enforces on a computer that `advice` describes.
    #[must_use]
    pub fn for_advice(advice: MemoryAdvice) -> Self {
        let count = |value: usize| u32::try_from(value).unwrap_or(u32::MAX);
        Self {
            default_memory_mb: advice.recommended_mb(),
            min_memory_mb: Memory::LOWEST_MAXIMUM_MB,
            max_memory_mb: advice.highest_mb(),
            total_memory_mb: advice.total_mb(),
            recommended_memory_mb: advice.recommended_mb(),
            max_name_length: count(InstanceName::MAX_LEN),
            max_jvm_arguments: count(JvmArguments::MAX_COUNT),
            max_jvm_argument_length: count(JvmArguments::MAX_LENGTH),
            min_window_side: Resolution::LOWEST_SIDE,
            max_window_side: Resolution::HIGHEST_SIDE,
        }
    }
}
