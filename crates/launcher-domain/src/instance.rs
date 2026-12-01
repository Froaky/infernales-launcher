//! Instances: isolated game folders, each tied to a Minecraft version.
//!
//! An instance lives in `instances/<id>/`. The folder is named after the [`InstanceId`], never
//! after the name the player chose, so renaming is free and no name can reach the disk. The
//! [`InstanceName`] is still kept safe as a folder name, so a future export can use it.

use std::cmp::Ordering;
use std::fmt;

use crate::launch::{DisplayMode, JvmArguments, Memory};
use crate::loader::{LoaderKind, LoaderVersion};
use crate::version::VersionId;

/// Stable identifier of an instance: 16 lowercase hexadecimal digits.
///
/// # Examples
///
/// ```
/// use launcher_domain::instance::InstanceId;
///
/// let id = InstanceId::from_bits(0x3f9a_0c1d_2e4b_5a69);
/// assert_eq!(id.as_str(), "3f9a0c1d2e4b5a69");
/// assert_eq!(InstanceId::parse("3f9a0c1d2e4b5a69"), Ok(id));
/// assert!(InstanceId::parse("../evil").is_err());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct InstanceId(String);

impl InstanceId {
    /// Number of hexadecimal digits.
    pub const LENGTH: usize = 16;

    /// The identifier written with the 64 bits of `bits`.
    #[must_use]
    pub fn from_bits(bits: u64) -> Self {
        Self(format!("{bits:016x}"))
    }

    /// Validates `raw` as an identifier.
    ///
    /// # Errors
    /// Returns [`InvalidInstanceId`] unless `raw` is exactly 16 lowercase hexadecimal digits.
    pub fn parse(raw: &str) -> Result<Self, InvalidInstanceId> {
        let is_valid = raw.len() == Self::LENGTH
            && raw
                .bytes()
                .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'));
        if is_valid {
            Ok(Self(raw.to_owned()))
        } else {
            Err(InvalidInstanceId)
        }
    }

    /// The identifier as text, also the name of its folder.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for InstanceId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// The text is not an instance identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("an instance identifier is 16 lowercase hexadecimal digits")]
pub struct InvalidInstanceId;

/// The name the player gives an instance: a label, also safe as a folder name everywhere.
///
/// Surrounding spaces are removed. It has 1 to [`InstanceName::MAX_LEN`] characters, none of
/// `\ / : * ? " < > |` or control characters, does not start or end with `.`, and is not a
/// name Windows reserves (`CON`, `NUL`, `COM1`…, with or without an extension).
///
/// # Examples
///
/// ```
/// use launcher_domain::instance::{InstanceName, InstanceNameError};
///
/// assert_eq!(InstanceName::parse("  Survival 1.21 ").unwrap().as_str(), "Survival 1.21");
/// assert_eq!(InstanceName::parse("con.txt"), Err(InstanceNameError::Reserved));
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct InstanceName(String);

/// Characters no file system accepts in a name (Windows is the strictest).
const FORBIDDEN_CHARACTERS: [char; 9] = ['\\', '/', ':', '*', '?', '"', '<', '>', '|'];
/// Names Windows reserves for devices, compared without case and without extension.
const RESERVED_NAMES: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

impl InstanceName {
    /// Longest accepted name, in characters.
    pub const MAX_LEN: usize = 32;

    /// Validates `raw`, without its surrounding spaces.
    ///
    /// # Errors
    /// Returns the first [`InstanceNameError`] found.
    pub fn parse(raw: &str) -> Result<Self, InstanceNameError> {
        let name = raw.trim();
        if name.is_empty() {
            return Err(InstanceNameError::Empty);
        }
        if name.chars().count() > Self::MAX_LEN {
            return Err(InstanceNameError::TooLong { max: Self::MAX_LEN });
        }
        if let Some(character) = name.chars().find(|c| is_forbidden(*c)) {
            return Err(InstanceNameError::InvalidCharacter { character });
        }
        if name.starts_with('.') || name.ends_with('.') {
            return Err(InstanceNameError::InvalidCharacter { character: '.' });
        }
        if is_reserved(name) {
            return Err(InstanceNameError::Reserved);
        }
        Ok(Self(name.to_owned()))
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn is_forbidden(character: char) -> bool {
    character.is_control() || FORBIDDEN_CHARACTERS.contains(&character)
}

fn is_reserved(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name).trim_end();
    RESERVED_NAMES
        .iter()
        .any(|reserved| reserved.eq_ignore_ascii_case(stem))
}

/// Why a text is not a valid instance name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum InstanceNameError {
    /// Nothing but spaces.
    #[error("the instance name is empty")]
    Empty,
    /// More characters than allowed.
    #[error("the instance name has more than {max} characters")]
    TooLong {
        /// The limit.
        max: usize,
    },
    /// A character that cannot be part of a folder name, or a `.` at either end.
    #[error("the instance name cannot contain {character:?}")]
    InvalidCharacter {
        /// The first refused character.
        character: char,
    },
    /// A device name Windows reserves.
    #[error("the instance name is reserved by the system")]
    Reserved,
}

/// The mod loader of an instance, with the build it was installed with. Exhaustive on purpose:
/// a new loader must be handled wherever instances are read, written or launched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Loader {
    /// Minecraft without mods.
    Vanilla,
    /// Minecraft with the Fabric loader.
    Fabric {
        /// The build of Fabric Loader the instance plays with.
        loader_version: LoaderVersion,
    },
}

impl Loader {
    /// Which kind of loader this is.
    #[must_use]
    pub fn kind(&self) -> LoaderKind {
        match self {
            Self::Vanilla => LoaderKind::Vanilla,
            Self::Fabric { .. } => LoaderKind::Fabric,
        }
    }

    /// The version file that plays `game` with this loader: the loader's profile, or `game`
    /// itself without one.
    #[must_use]
    pub fn launch_version(&self, game: &VersionId) -> VersionId {
        match self {
            Self::Vanilla => game.clone(),
            Self::Fabric { loader_version } => LoaderKind::Fabric
                .profile_id(game, loader_version)
                .unwrap_or_else(|| game.clone()),
        }
    }
}

/// A moment, in whole seconds since the Unix epoch. The clock is read outside the domain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Timestamp(u64);

impl Timestamp {
    /// The moment `seconds` after the Unix epoch.
    #[must_use]
    pub const fn from_unix_seconds(seconds: u64) -> Self {
        Self(seconds)
    }

    /// Seconds since the Unix epoch.
    #[must_use]
    pub const fn unix_seconds(self) -> u64 {
        self.0
    }
}

/// An isolated installation: its own game folder (worlds, options, logs) and its choices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instance {
    /// Stable identifier, also its folder name.
    pub id: InstanceId,
    /// The name the player chose.
    pub name: InstanceName,
    /// The Minecraft version it plays.
    pub version: VersionId,
    /// Its mod loader.
    pub loader: Loader,
    /// Memory for the game.
    pub memory: Memory,
    /// Extra JVM arguments, after the memory ones.
    pub jvm_arguments: JvmArguments,
    /// How the game's window is shown.
    pub display: DisplayMode,
    /// When it was created.
    pub created_at: Timestamp,
    /// When it was last played, if ever.
    pub last_played: Option<Timestamp>,
}

/// What the player can change about how an instance plays, all at once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstanceSettings {
    /// Memory for the game.
    pub memory: Memory,
    /// Extra JVM arguments, after the memory ones.
    pub jvm_arguments: JvmArguments,
    /// How the game's window is shown.
    pub display: DisplayMode,
}

impl Instance {
    /// The version file the game starts from: the Minecraft version, or the profile of its
    /// loader, which inherits everything else from that version.
    #[must_use]
    pub fn launch_version(&self) -> VersionId {
        self.loader.launch_version(&self.version)
    }

    /// The settings the player can change.
    #[must_use]
    pub fn settings(&self) -> InstanceSettings {
        InstanceSettings {
            memory: self.memory,
            jvm_arguments: self.jvm_arguments.clone(),
            display: self.display,
        }
    }

    /// This instance with `settings` instead of its own.
    #[must_use]
    pub fn with_settings(self, settings: InstanceSettings) -> Self {
        Self {
            memory: settings.memory,
            jvm_arguments: settings.jvm_arguments,
            display: settings.display,
            ..self
        }
    }

    /// This instance with another name. Its identifier, and so its folder, does not change.
    #[must_use]
    pub fn renamed(self, name: InstanceName) -> Self {
        Self { name, ..self }
    }

    /// A copy under a new identifier and name: same version, loader and settings, created at
    /// `now` and never played.
    #[must_use]
    pub fn copy_as(&self, id: InstanceId, name: InstanceName, now: Timestamp) -> Self {
        Self {
            id,
            name,
            created_at: now,
            last_played: None,
            ..self.clone()
        }
    }
}

/// The order of the instance list: played ones first, most recent first; then the ones never
/// played, newest first. The identifier breaks ties so the order is always the same.
#[must_use]
pub fn library_order(a: &Instance, b: &Instance) -> Ordering {
    b.last_played
        .cmp(&a.last_played)
        .then_with(|| b.created_at.cmp(&a.created_at))
        .then_with(|| a.id.cmp(&b.id))
}

#[cfg(test)]
#[path = "instance_tests.rs"]
mod tests;
