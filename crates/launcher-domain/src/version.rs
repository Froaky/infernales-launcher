//! Minecraft version identity.

pub mod arguments;
pub mod details;
pub mod inheritance;
pub mod library;
pub mod maven;
pub mod rules;

use std::fmt;

/// The identifier of a Minecraft version, such as `1.21.4` or `24w10a`.
///
/// # Examples
///
/// ```
/// use launcher_domain::version::VersionId;
///
/// assert_eq!(VersionId::parse("1.21.4").unwrap().as_str(), "1.21.4");
/// assert!(VersionId::parse("  ").is_err());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct VersionId(String);

impl VersionId {
    /// Wraps a non-empty identifier. Surrounding whitespace is rejected, not trimmed.
    ///
    /// # Errors
    /// Returns [`VersionIdError::Empty`] when `raw` is empty or blank, and
    /// [`VersionIdError::SurroundingWhitespace`] when it has leading or trailing spaces.
    pub fn parse(raw: &str) -> Result<Self, VersionIdError> {
        if raw.trim().is_empty() {
            return Err(VersionIdError::Empty);
        }
        if raw.trim() != raw {
            return Err(VersionIdError::SurroundingWhitespace);
        }
        Ok(Self(raw.to_owned()))
    }

    /// An identifier the domain builds from parts that are valid already (a prefix and other
    /// identifiers), so it cannot be empty or start or end with whitespace.
    pub(crate) fn derived(raw: String) -> Self {
        Self(raw)
    }

    /// The validated identifier.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for VersionId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// Why a version identifier was rejected.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum VersionIdError {
    /// The identifier is empty or only whitespace.
    #[error("a version id cannot be empty")]
    Empty,
    /// The identifier starts or ends with whitespace.
    #[error("a version id cannot start or end with whitespace")]
    SurroundingWhitespace,
}

/// The release channel a version belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VersionKind {
    /// A stable release.
    Release,
    /// A development snapshot.
    Snapshot,
    /// A historical beta.
    OldBeta,
    /// A historical alpha.
    OldAlpha,
}

/// The minimum information needed to list a version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionSummary {
    /// Version identifier.
    pub id: VersionId,
    /// Release channel.
    pub kind: VersionKind,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_release_and_snapshot_identifiers() {
        assert!(VersionId::parse("1.21.4").is_ok());
        assert!(VersionId::parse("24w10a").is_ok());
    }

    #[test]
    fn rejects_empty_identifiers() {
        assert_eq!(VersionId::parse(""), Err(VersionIdError::Empty));
        assert_eq!(VersionId::parse("   "), Err(VersionIdError::Empty));
    }

    #[test]
    fn rejects_surrounding_whitespace() {
        assert_eq!(
            VersionId::parse(" 1.21"),
            Err(VersionIdError::SurroundingWhitespace)
        );
    }
}
