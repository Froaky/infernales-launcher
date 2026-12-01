//! Maven coordinates (`group:artifact:version[:classifier][@extension]`) and the repository
//! layout derived from them.

use std::fmt;

const DEFAULT_EXTENSION: &str = "jar";
const FORBIDDEN_CHARACTERS: [char; 5] = ['/', '\\', ':', '@', '\0'];

/// The coordinates of a library in a Maven repository.
///
/// Accepted forms: `group:artifact:version`, `group:artifact:version:classifier`, and either
/// of them followed by `@extension` (the extension defaults to `jar`).
///
/// # Examples
///
/// ```
/// use launcher_domain::version::maven::MavenCoordinates;
///
/// let natives = MavenCoordinates::parse("org.lwjgl:lwjgl:3.3.1:natives-windows").unwrap();
/// assert_eq!(
///     natives.artifact_path(),
///     "org/lwjgl/lwjgl/3.3.1/lwjgl-3.3.1-natives-windows.jar"
/// );
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MavenCoordinates {
    group: String,
    artifact: String,
    version: String,
    classifier: Option<String>,
    extension: String,
}

impl MavenCoordinates {
    /// Parses the coordinates. Every part must be non-empty and free of path separators, so
    /// the derived path never leaves the repository.
    ///
    /// # Errors
    /// Returns [`MavenCoordinatesError`] when the text has the wrong shape or an invalid part.
    pub fn parse(raw: &str) -> Result<Self, MavenCoordinatesError> {
        let (coordinates, extension) = match raw.split_once('@') {
            Some((coordinates, extension)) => (coordinates, extension),
            None => (raw, DEFAULT_EXTENSION),
        };
        let parts: Vec<&str> = coordinates.split(':').collect();
        let (group, artifact, version, classifier) = match parts.as_slice() {
            [group, artifact, version] => (*group, *artifact, *version, None),
            [group, artifact, version, classifier] => {
                (*group, *artifact, *version, Some(*classifier))
            }
            _ => return Err(MavenCoordinatesError::WrongShape),
        };
        validate_group(group)?;
        for part in [artifact, version, extension].into_iter().chain(classifier) {
            validate_part(part)?;
        }
        Ok(Self {
            group: group.to_owned(),
            artifact: artifact.to_owned(),
            version: version.to_owned(),
            classifier: classifier.map(str::to_owned),
            extension: extension.to_owned(),
        })
    }

    /// The group, such as `com.mojang`.
    #[must_use]
    pub fn group(&self) -> &str {
        &self.group
    }

    /// The artifact name, such as `authlib`.
    #[must_use]
    pub fn artifact(&self) -> &str {
        &self.artifact
    }

    /// The version text, such as `2.1.28`.
    #[must_use]
    pub fn version(&self) -> &str {
        &self.version
    }

    /// The path of the file inside a Maven repository:
    /// `group/as/folders/artifact/version/artifact-version[-classifier].extension`.
    #[must_use]
    pub fn artifact_path(&self) -> String {
        let classifier = self
            .classifier
            .as_ref()
            .map(|classifier| format!("-{classifier}"))
            .unwrap_or_default();
        format!(
            "{group}/{artifact}/{version}/{artifact}-{version}{classifier}.{extension}",
            group = self.group.replace('.', "/"),
            artifact = self.artifact,
            version = self.version,
            extension = self.extension,
        )
    }

    /// Whether both coordinates name the same library, ignoring the version.
    ///
    /// The classifier counts: `lwjgl` and `lwjgl:natives-windows` are different libraries.
    #[must_use]
    pub fn is_same_library(&self, other: &Self) -> bool {
        self.group == other.group
            && self.artifact == other.artifact
            && self.classifier == other.classifier
    }
}

fn validate_group(group: &str) -> Result<(), MavenCoordinatesError> {
    if group.split('.').any(str::is_empty) {
        return Err(MavenCoordinatesError::InvalidPart);
    }
    validate_part(group)
}

fn validate_part(part: &str) -> Result<(), MavenCoordinatesError> {
    let is_valid =
        !part.is_empty() && part != "." && part != ".." && !part.contains(FORBIDDEN_CHARACTERS);
    if is_valid {
        Ok(())
    } else {
        Err(MavenCoordinatesError::InvalidPart)
    }
}

impl fmt::Display for MavenCoordinates {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}:{}:{}",
            self.group, self.artifact, self.version
        )?;
        if let Some(classifier) = &self.classifier {
            write!(formatter, ":{classifier}")?;
        }
        if self.extension != DEFAULT_EXTENSION {
            write!(formatter, "@{}", self.extension)?;
        }
        Ok(())
    }
}

/// Why Maven coordinates were rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum MavenCoordinatesError {
    /// The text does not have three or four `:`-separated parts.
    #[error("maven coordinates need three or four parts separated by `:`")]
    WrongShape,
    /// A part is empty or contains a path separator.
    #[error("a part of the maven coordinates is empty or contains a forbidden character")]
    InvalidPart,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path_of(raw: &str) -> String {
        MavenCoordinates::parse(raw).unwrap().artifact_path()
    }

    #[test]
    fn derives_the_path_of_three_part_coordinates() {
        assert_eq!(
            path_of("net.fabricmc:fabric-loader:0.20.1"),
            "net/fabricmc/fabric-loader/0.20.1/fabric-loader-0.20.1.jar"
        );
    }

    #[test]
    fn derives_the_path_of_coordinates_with_a_classifier() {
        assert_eq!(
            path_of("org.lwjgl:lwjgl:3.3.1:natives-windows"),
            "org/lwjgl/lwjgl/3.3.1/lwjgl-3.3.1-natives-windows.jar"
        );
    }

    #[test]
    fn derives_the_path_of_coordinates_with_an_extension() {
        assert_eq!(path_of("g.h:a:1.0@zip"), "g/h/a/1.0/a-1.0.zip");
        assert_eq!(path_of("g:a:1.0:c@zip"), "g/a/1.0/a-1.0-c.zip");
    }

    #[test]
    fn prints_the_original_text() {
        for raw in ["g.h:a:1", "g:a:1:c", "g:a:1@zip", "g:a:1:c@zip"] {
            assert_eq!(MavenCoordinates::parse(raw).unwrap().to_string(), raw);
        }
    }

    #[test]
    fn rejects_the_wrong_number_of_parts() {
        for raw in ["g:a", "g:a:1:c:x", "g"] {
            assert_eq!(
                MavenCoordinates::parse(raw),
                Err(MavenCoordinatesError::WrongShape),
                "{raw}"
            );
        }
    }

    #[test]
    fn rejects_parts_that_could_escape_the_repository() {
        for raw in [
            "g:..:1",
            "g:a/b:1",
            "g:a:1@",
            "g..h:a:1",
            ".g:a:1",
            "g:a:1@z/ip",
            "g:a:",
        ] {
            assert_eq!(
                MavenCoordinates::parse(raw),
                Err(MavenCoordinatesError::InvalidPart),
                "{raw}"
            );
        }
    }

    #[test]
    fn compares_libraries_without_the_version() {
        let old = MavenCoordinates::parse("org.ow2.asm:asm:9.6").unwrap();
        let new = MavenCoordinates::parse("org.ow2.asm:asm:9.10.1").unwrap();
        let natives = MavenCoordinates::parse("org.ow2.asm:asm:9.6:natives").unwrap();
        assert!(old.is_same_library(&new));
        assert!(!old.is_same_library(&natives));
    }
}
