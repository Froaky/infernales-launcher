//! Player identity rules.

use std::fmt::{self, Write as _};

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

/// Text that precedes the player name in the digest of an offline UUID, as Minecraft does.
const OFFLINE_SEED_PREFIX: &str = "OfflinePlayer:";
/// Value of the access token of an offline account: the game accepts any text and checks
/// nothing without a server.
const OFFLINE_ACCESS_TOKEN: &str = "0";
/// User type of an account without Microsoft sign-in.
const OFFLINE_USER_TYPE: &str = "legacy";
/// Bytes in a UUID.
const UUID_LENGTH: usize = 16;

/// A player's UUID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlayerUuid([u8; UUID_LENGTH]);

impl PlayerUuid {
    /// The name-based (version 3) UUID made from the MD5 digest of a name: the version and
    /// variant bits of RFC 4122 are set over `md5`.
    #[must_use]
    pub fn from_md5(md5: [u8; UUID_LENGTH]) -> Self {
        let mut bytes = md5;
        bytes[6] = (bytes[6] & 0x0f) | 0x30;
        bytes[8] = (bytes[8] & 0x3f) | 0x80;
        Self(bytes)
    }

    /// The 32 hexadecimal digits without dashes, the form the game receives in `--uuid`.
    #[must_use]
    pub fn simple(&self) -> String {
        self.0.iter().fold(String::new(), |mut text, byte| {
            // Writing to a String cannot fail.
            let _ = write!(text, "{byte:02x}");
            text
        })
    }
}

impl fmt::Display for PlayerUuid {
    /// The usual form: `8-4-4-4-12` hexadecimal digits in lowercase.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let simple = self.simple();
        let groups = [
            &simple[0..8],
            &simple[8..12],
            &simple[12..16],
            &simple[16..20],
            &simple[20..32],
        ];
        formatter.write_str(&groups.join("-"))
    }
}

/// An account that plays without Microsoft sign-in, so only on servers that allow it.
///
/// # Examples
///
/// ```
/// use launcher_domain::account::{OfflineAccount, PlayerName};
///
/// let name = PlayerName::parse("Notch").unwrap();
/// assert_eq!(OfflineAccount::digest_input(&name), "OfflinePlayer:Notch");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfflineAccount {
    name: PlayerName,
    uuid: PlayerUuid,
}

impl OfflineAccount {
    /// The text whose MD5 digest becomes the UUID of `name`: `OfflinePlayer:<name>`. The game
    /// and servers in offline mode derive the same UUID, so a player keeps their saves.
    #[must_use]
    pub fn digest_input(name: &PlayerName) -> String {
        format!("{OFFLINE_SEED_PREFIX}{name}")
    }

    /// The account of `name`, given the MD5 digest of [`OfflineAccount::digest_input`].
    #[must_use]
    pub fn from_digest(name: PlayerName, md5: [u8; UUID_LENGTH]) -> Self {
        Self {
            name,
            uuid: PlayerUuid::from_md5(md5),
        }
    }

    /// The player name.
    #[must_use]
    pub fn name(&self) -> &PlayerName {
        &self.name
    }

    /// The UUID derived from the name.
    #[must_use]
    pub fn uuid(&self) -> PlayerUuid {
        self.uuid
    }

    /// The access token the game receives. Offline it is a placeholder, but it is still
    /// treated as a secret when the command is shown.
    #[must_use]
    pub fn access_token(&self) -> &'static str {
        OFFLINE_ACCESS_TOKEN
    }

    /// The user type the game receives (`legacy`).
    #[must_use]
    pub fn user_type(&self) -> &'static str {
        OFFLINE_USER_TYPE
    }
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

    /// MD5 of `OfflinePlayer:Notch`, computed outside this code base.
    const NOTCH_MD5: [u8; 16] = [
        0xb5, 0x0a, 0xd3, 0x85, 0x82, 0x9d, 0xa1, 0x41, 0xa2, 0x16, 0x7e, 0x7d, 0x75, 0x39, 0xba,
        0x7f,
    ];

    #[test]
    fn sets_the_version_and_variant_bits_of_a_name_based_uuid() {
        let uuid = PlayerUuid::from_md5(NOTCH_MD5);
        assert_eq!(uuid.to_string(), "b50ad385-829d-3141-a216-7e7d7539ba7f");
        assert_eq!(uuid.simple(), "b50ad385829d3141a2167e7d7539ba7f");
    }

    #[test]
    fn derives_the_offline_account_from_the_name() {
        let name = PlayerName::parse("Notch").unwrap();
        assert_eq!(OfflineAccount::digest_input(&name), "OfflinePlayer:Notch");

        let account = OfflineAccount::from_digest(name.clone(), NOTCH_MD5);

        assert_eq!(account.name(), &name);
        assert_eq!(
            account.uuid().to_string(),
            "b50ad385-829d-3141-a216-7e7d7539ba7f"
        );
        assert_eq!(account.access_token(), "0");
        assert_eq!(account.user_type(), "legacy");
    }
}
