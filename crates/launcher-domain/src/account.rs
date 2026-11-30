//! Player identity rules.

use std::fmt;

/// A player name that is known to be valid.
///
/// A valid name has between [`PlayerName::MIN_LEN`] and [`PlayerName::MAX_LEN`] characters and
/// contains only ASCII letters, digits and underscores. Once a value of this type exists, no
/// other code needs to validate the name again ("parse, don't validate").
///
/// # Examples
///
/// ```
/// use launcher_domain::account::PlayerName;
///
/// let name = PlayerName::parse("Steve_01").unwrap();
/// assert_eq!(name.as_str(), "Steve_01");
/// assert!(PlayerName::parse("no spaces").is_err());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PlayerName(String);

impl PlayerName {
    /// Shortest accepted name, in characters.
    pub const MIN_LEN: usize = 3;
    /// Longest accepted name, in characters.
    pub const MAX_LEN: usize = 16;

    /// Validates `raw` and wraps it.
    ///
    /// # Errors
    /// Returns [`PlayerNameError::InvalidLength`] when the length is out of range, or
    /// [`PlayerNameError::InvalidCharacter`] when it contains anything but ASCII letters,
    /// digits or underscores.
    pub fn parse(raw: &str) -> Result<Self, PlayerNameError> {
        let length = raw.chars().count();
        if !(Self::MIN_LEN..=Self::MAX_LEN).contains(&length) {
            return Err(PlayerNameError::InvalidLength { length });
        }
        if let Some(character) = raw.chars().find(|c| !is_allowed_character(*c)) {
            return Err(PlayerNameError::InvalidCharacter { character });
        }
        Ok(Self(raw.to_owned()))
    }

    /// The validated name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for PlayerName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

fn is_allowed_character(character: char) -> bool {
    character.is_ascii_alphanumeric() || character == '_'
}

/// Why a player name was rejected.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PlayerNameError {
    /// The name is shorter or longer than allowed.
    #[error("a player name must have between 3 and 16 characters, got {length}")]
    InvalidLength {
        /// Number of characters received.
        length: usize,
    },
    /// The name contains a character that is not allowed.
    #[error("a player name can only contain letters, digits and underscores, found {character:?}")]
    InvalidCharacter {
        /// First offending character.
        character: char,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_letters_digits_and_underscores() {
        assert!(PlayerName::parse("Steve_01").is_ok());
    }

    #[test]
    fn accepts_the_shortest_and_longest_names() {
        assert!(PlayerName::parse("abc").is_ok());
        assert!(PlayerName::parse("a".repeat(16).as_str()).is_ok());
    }

    #[test]
    fn rejects_names_that_are_too_short() {
        assert_eq!(
            PlayerName::parse("ab"),
            Err(PlayerNameError::InvalidLength { length: 2 })
        );
    }

    #[test]
    fn rejects_names_that_are_too_long() {
        let result = PlayerName::parse("a".repeat(17).as_str());
        assert_eq!(result, Err(PlayerNameError::InvalidLength { length: 17 }));
    }

    #[test]
    fn rejects_spaces_and_symbols() {
        assert_eq!(
            PlayerName::parse("two words"),
            Err(PlayerNameError::InvalidCharacter { character: ' ' })
        );
        assert!(PlayerName::parse("steve!").is_err());
    }

    #[test]
    fn rejects_non_ascii_letters() {
        assert!(PlayerName::parse("niño_01").is_err());
    }
}
