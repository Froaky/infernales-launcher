//! Shapes of instances as the UI sees them.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::error::UiError;

/// The mod loader of an instance. Only plain Minecraft exists for now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub enum LoaderDto {
    /// Minecraft without mods.
    Vanilla,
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
    /// Maximum memory for the game, in megabytes.
    pub memory_mb: u32,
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
    /// Maximum memory in megabytes; 2048 when `null`.
    pub memory_mb: Option<u32>,
}

/// Limits the UI shows next to the memory and name inputs. They come from the core rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct InstanceLimitsDto {
    /// Memory used when the player does not choose one, in megabytes.
    pub default_memory_mb: u32,
    /// Smallest accepted maximum memory, in megabytes.
    pub min_memory_mb: u32,
    /// Largest accepted maximum memory, in megabytes.
    pub max_memory_mb: u32,
    /// Longest accepted instance name, in characters.
    pub max_name_length: u32,
}
