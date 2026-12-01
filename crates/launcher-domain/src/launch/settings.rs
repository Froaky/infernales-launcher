//! What the player can choose about a launch: memory, window size, folders.

use super::HostPath;

/// Memory for the game, in megabytes: the JVM's `-Xmx` and `-Xms`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Memory {
    maximum_mb: u32,
    minimum_mb: u32,
}

impl Memory {
    /// The maximum when the player does not choose one, as the official launcher uses.
    pub const DEFAULT_MAXIMUM_MB: u32 = 2048;
    /// The smallest maximum accepted: less does not start modern versions.
    pub const LOWEST_MAXIMUM_MB: u32 = 512;
    /// The largest maximum accepted: 64 GiB. The domain does not know how much memory the
    /// computer has, so this is a fixed ceiling: above what any player's computer gives a game
    /// and low enough to catch a typing mistake such as an extra zero. Whether the computer can
    /// really give that much is not decided here.
    pub const HIGHEST_MAXIMUM_MB: u32 = 64 * 1024;
    /// The starting memory, unless the maximum is lower.
    const MINIMUM_MB: u32 = 512;

    /// `maximum_mb` as the maximum; the starting memory is 512 MB or the maximum if lower.
    ///
    /// # Errors
    /// Returns [`MemoryError`] when `maximum_mb` is outside the accepted range.
    pub fn with_maximum(maximum_mb: u32) -> Result<Self, MemoryError> {
        if !(Self::LOWEST_MAXIMUM_MB..=Self::HIGHEST_MAXIMUM_MB).contains(&maximum_mb) {
            return Err(MemoryError { maximum_mb });
        }
        Ok(Self {
            maximum_mb,
            minimum_mb: Self::MINIMUM_MB.min(maximum_mb),
        })
    }

    /// The maximum memory, in megabytes.
    #[must_use]
    pub const fn maximum_mb(&self) -> u32 {
        self.maximum_mb
    }

    /// The JVM arguments: `-Xmx<max>M` and `-Xms<min>M`.
    #[must_use]
    pub fn jvm_arguments(&self) -> [String; 2] {
        [
            format!("-Xmx{}M", self.maximum_mb),
            format!("-Xms{}M", self.minimum_mb),
        ]
    }
}

impl Default for Memory {
    fn default() -> Self {
        Self {
            maximum_mb: Self::DEFAULT_MAXIMUM_MB,
            minimum_mb: Self::MINIMUM_MB,
        }
    }
}

/// The maximum memory is outside the accepted range.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error(
    "the maximum memory must be between {} and {} MB, got {maximum_mb}",
    Memory::LOWEST_MAXIMUM_MB,
    Memory::HIGHEST_MAXIMUM_MB
)]
pub struct MemoryError {
    /// The refused value.
    pub maximum_mb: u32,
}

/// A window size for the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Resolution {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}

/// The choices that shape the command, beyond the version and the account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchSettings {
    /// Memory for the game.
    pub memory: Memory,
    /// Window size; the game's default when absent.
    pub resolution: Option<Resolution>,
    /// Version of this launcher, which the game receives as `${launcher_version}`.
    pub launcher_version: String,
}

/// Where the shared data and the game's own files are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameFolders {
    /// The data folder: libraries, assets, versions and runtimes live under it.
    pub data: HostPath,
    /// The game folder: saves, options, screenshots and logs.
    pub game: HostPath,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_two_gigabytes_by_default() {
        assert_eq!(Memory::default().jvm_arguments(), ["-Xmx2048M", "-Xms512M"]);
    }

    #[test]
    fn starts_with_512_megabytes_unless_the_maximum_is_lower() {
        let large = Memory::with_maximum(6144).unwrap();
        assert_eq!(large.jvm_arguments(), ["-Xmx6144M", "-Xms512M"]);
        let small = Memory::with_maximum(512).unwrap();
        assert_eq!(small.jvm_arguments(), ["-Xmx512M", "-Xms512M"]);
    }

    #[test]
    fn refuses_a_maximum_out_of_range() {
        assert_eq!(
            Memory::with_maximum(256),
            Err(MemoryError { maximum_mb: 256 })
        );
        assert!(Memory::with_maximum(Memory::HIGHEST_MAXIMUM_MB + 1).is_err());
    }

    #[test]
    fn refuses_a_terabyte_that_used_to_be_accepted() {
        assert_eq!(
            Memory::with_maximum(1_048_576),
            Err(MemoryError {
                maximum_mb: 1_048_576
            })
        );
    }

    #[test]
    fn accepts_exactly_sixty_four_gigabytes_and_no_more() {
        assert_eq!(Memory::HIGHEST_MAXIMUM_MB, 65_536);
        let highest = Memory::with_maximum(65_536).unwrap();
        assert_eq!(highest.jvm_arguments(), ["-Xmx65536M", "-Xms512M"]);
        assert!(Memory::with_maximum(65_537).is_err());
    }

    #[test]
    fn explains_the_accepted_range_when_it_refuses() {
        let error = Memory::with_maximum(1_048_576).unwrap_err();
        assert_eq!(
            error.to_string(),
            "the maximum memory must be between 512 and 65536 MB, got 1048576"
        );
    }
}
