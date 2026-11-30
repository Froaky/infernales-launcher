//! The single sanitization point for paths that come from remote data (JSON, archives).

use std::fmt;

/// A relative path, with `/` separators, that cannot leave the folder it is joined to.
///
/// Every path read from remote data must become a `RelativePath` before it is used
/// (`AGENTS.md`, section 10). It rejects absolute paths, drive letters, `..`, `.`, empty
/// segments and backslashes.
///
/// # Examples
///
/// ```
/// use launcher_domain::relative_path::RelativePath;
///
/// assert!(RelativePath::parse("org/lwjgl/lwjgl/3.3.1/lwjgl-3.3.1.jar").is_ok());
/// assert!(RelativePath::parse("../outside.jar").is_err());
/// assert!(RelativePath::parse("/etc/passwd").is_err());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RelativePath(String);

impl RelativePath {
    /// Validates `raw` and wraps it.
    ///
    /// # Errors
    /// Returns a [`RelativePathError`] describing the first problem found.
    pub fn parse(raw: &str) -> Result<Self, RelativePathError> {
        if raw.is_empty() {
            return Err(RelativePathError::Empty);
        }
        if raw.contains(['\\', ':', '\0']) {
            return Err(RelativePathError::ForbiddenCharacter);
        }
        if raw.starts_with('/') {
            return Err(RelativePathError::Absolute);
        }
        if raw
            .split('/')
            .any(|segment| matches!(segment, "" | "." | ".."))
        {
            return Err(RelativePathError::InvalidSegment);
        }
        Ok(Self(raw.to_owned()))
    }

    /// Validates `raw` as a single segment: a file or folder name with no `/`.
    ///
    /// # Errors
    /// Returns [`RelativePathError::NotASingleSegment`] when `raw` has a `/`, or the error of
    /// [`RelativePath::parse`].
    pub fn parse_segment(raw: &str) -> Result<Self, RelativePathError> {
        if raw.contains('/') {
            return Err(RelativePathError::NotASingleSegment);
        }
        Self::parse(raw)
    }

    /// This path followed by `other`. Two valid relative paths always make a valid one.
    #[must_use]
    pub fn join(&self, other: &RelativePath) -> RelativePath {
        Self(format!("{}/{}", self.0, other.0))
    }

    /// The validated path, with `/` separators.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for RelativePath {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// Why a path was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum RelativePathError {
    /// The path is empty.
    #[error("the path is empty")]
    Empty,
    /// The path starts at the root of the file system.
    #[error("the path is absolute")]
    Absolute,
    /// The path contains a backslash, a colon (drive letters, alternate streams) or a NUL.
    #[error("the path contains a forbidden character")]
    ForbiddenCharacter,
    /// The path has an empty, `.` or `..` segment.
    #[error("the path has an empty, `.` or `..` segment")]
    InvalidSegment,
    /// A single name was expected, but the text has a `/`.
    #[error("the name must not contain a `/`")]
    NotASingleSegment,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_a_nested_relative_path() {
        let path = RelativePath::parse("a/b/c.jar").unwrap();
        assert_eq!(path.as_str(), "a/b/c.jar");
    }

    #[test]
    fn rejects_parent_and_current_segments() {
        for raw in ["../a", "a/../b", "a/..", "./a", "a/./b"] {
            assert_eq!(
                RelativePath::parse(raw),
                Err(RelativePathError::InvalidSegment),
                "{raw}"
            );
        }
    }

    #[test]
    fn rejects_absolute_paths_and_drive_letters() {
        assert_eq!(RelativePath::parse("/a"), Err(RelativePathError::Absolute));
        assert_eq!(
            RelativePath::parse("C:/a"),
            Err(RelativePathError::ForbiddenCharacter)
        );
    }

    #[test]
    fn rejects_backslashes() {
        assert_eq!(
            RelativePath::parse(r"a\..\b"),
            Err(RelativePathError::ForbiddenCharacter)
        );
    }

    #[test]
    fn rejects_empty_paths_and_segments() {
        assert_eq!(RelativePath::parse(""), Err(RelativePathError::Empty));
        assert_eq!(
            RelativePath::parse("a//b"),
            Err(RelativePathError::InvalidSegment)
        );
        assert_eq!(
            RelativePath::parse("a/"),
            Err(RelativePathError::InvalidSegment)
        );
    }

    #[test]
    fn joins_two_paths() {
        let base = RelativePath::parse("shared/libraries").unwrap();
        let file = RelativePath::parse("org/a/1/a-1.jar").unwrap();
        assert_eq!(
            base.join(&file).as_str(),
            "shared/libraries/org/a/1/a-1.jar"
        );
    }

    #[test]
    fn accepts_a_single_segment_and_rejects_nested_or_unsafe_ones() {
        assert_eq!(
            RelativePath::parse_segment("1.20.1").unwrap().as_str(),
            "1.20.1"
        );
        assert_eq!(
            RelativePath::parse_segment("a/b"),
            Err(RelativePathError::NotASingleSegment)
        );
        assert_eq!(
            RelativePath::parse_segment(".."),
            Err(RelativePathError::InvalidSegment)
        );
        assert_eq!(
            RelativePath::parse_segment("C:"),
            Err(RelativePathError::ForbiddenCharacter)
        );
    }
}
