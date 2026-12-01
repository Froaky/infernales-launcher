//! Identifiers that a mod source gives to projects and to their versions.

use std::fmt;

/// Longest identifier accepted. Modrinth ids have 8 characters and slugs up to 64.
const MAX_LEN: usize = 64;

/// The text is not an identifier of a project or of a version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("an identifier is 1 to 64 letters, digits, `-` or `_`")]
pub struct InvalidModId;

fn is_valid(raw: &str) -> bool {
    !raw.is_empty()
        && raw.len() <= MAX_LEN
        && raw
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
}

/// A project of a mod source: its id, or its slug. Modrinth accepts both in the same place of
/// an address, so they share one type; the letters and digits keep it safe as a path segment.
///
/// # Examples
///
/// ```
/// use launcher_domain::mods::ProjectId;
///
/// assert!(ProjectId::parse("AANobbMI").is_ok());
/// assert!(ProjectId::parse("ferrite-core").is_ok());
/// assert!(ProjectId::parse("../etc").is_err());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ProjectId(String);

impl ProjectId {
    /// Validates `raw`.
    ///
    /// # Errors
    /// Returns [`InvalidModId`] unless `raw` is 1 to 64 letters, digits, `-` or `_`.
    pub fn parse(raw: &str) -> Result<Self, InvalidModId> {
        if is_valid(raw) {
            Ok(Self(raw.to_owned()))
        } else {
            Err(InvalidModId)
        }
    }

    /// The identifier.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ProjectId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// One version of a project, as a mod source names it.
///
/// # Examples
///
/// ```
/// use launcher_domain::mods::ModVersionId;
///
/// assert!(ModVersionId::parse("s5eFLITc").is_ok());
/// assert!(ModVersionId::parse("a b").is_err());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ModVersionId(String);

impl ModVersionId {
    /// Validates `raw`.
    ///
    /// # Errors
    /// Returns [`InvalidModId`] unless `raw` is 1 to 64 letters, digits, `-` or `_`.
    pub fn parse(raw: &str) -> Result<Self, InvalidModId> {
        if is_valid(raw) {
            Ok(Self(raw.to_owned()))
        } else {
            Err(InvalidModId)
        }
    }

    /// The identifier.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ModVersionId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_ids_and_slugs() {
        for raw in ["AANobbMI", "ferrite-core", "mod_menu", "a"] {
            assert!(ProjectId::parse(raw).is_ok(), "{raw}");
            assert!(ModVersionId::parse(raw).is_ok(), "{raw}");
        }
    }

    #[test]
    fn rejects_anything_that_could_change_an_address() {
        let too_long = "a".repeat(MAX_LEN + 1);
        for raw in [
            "", "a/b", "..", "a b", "a?b=c", "a#b", "a%2fb", "é", &too_long,
        ] {
            assert_eq!(ProjectId::parse(raw), Err(InvalidModId), "{raw}");
            assert_eq!(ModVersionId::parse(raw), Err(InvalidModId), "{raw}");
        }
    }

    #[test]
    fn keeps_the_text_as_it_was_given() {
        assert_eq!(ProjectId::parse("Sodium").unwrap().as_str(), "Sodium");
        assert_eq!(ModVersionId::parse("x1").unwrap().to_string(), "x1");
    }
}
