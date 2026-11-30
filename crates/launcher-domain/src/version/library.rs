//! Libraries a version needs on its classpath, and their native files.

use std::collections::BTreeMap;

use crate::integrity::Sha1Hex;
use crate::relative_path::RelativePath;

use super::maven::MavenCoordinates;
use super::rules::{Environment, OsName, Rule, is_allowed};

/// Placeholder that old versions put in native classifiers, replaced by `32` or `64`.
const ARCH_PLACEHOLDER: &str = "${arch}";

/// A file of a library: where it goes inside the libraries folder and where it comes from.
///
/// The hash and the size are optional because plain Maven entries (for example in some mod
/// loader profiles) may omit them; the downloader must then obtain the hash before trusting
/// the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryArtifact {
    /// Location inside the libraries folder.
    pub path: RelativePath,
    /// Download address. Kept as data: it is checked against the allowed hosts when used.
    pub url: String,
    /// Expected SHA-1 digest, when published.
    pub sha1: Option<Sha1Hex>,
    /// Expected size in bytes, when published.
    pub size: Option<u64>,
}

/// The native classifier an old-style library uses on one system (`natives` in the JSON).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeClassifier {
    /// System the classifier is for.
    pub os: OsName,
    /// Classifier name, possibly with the `${arch}` placeholder (`natives-windows-${arch}`).
    pub classifier: String,
}

/// A library of a version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Library {
    /// Maven coordinates (`name` in the JSON).
    pub coordinates: MavenCoordinates,
    /// The main file, when the library has one. Old native-only entries do not.
    pub artifact: Option<LibraryArtifact>,
    /// Native classifiers by system (old format, up to 1.18).
    pub natives: Vec<NativeClassifier>,
    /// Native files by classifier name (old format, up to 1.18).
    pub native_artifacts: BTreeMap<String, LibraryArtifact>,
    /// Path prefixes to skip when extracting the native files (`extract.exclude`).
    pub extract_excludes: Vec<String>,
    /// When the library is used.
    pub rules: Vec<Rule>,
}

impl Library {
    /// Whether the library is used in `environment`.
    #[must_use]
    pub fn applies_to(&self, environment: &Environment) -> bool {
        is_allowed(&self.rules, environment)
    }

    /// The native classifier for `environment`, with `${arch}` already replaced.
    #[must_use]
    pub fn native_classifier(&self, environment: &Environment) -> Option<String> {
        self.natives
            .iter()
            .find(|native| native.os == environment.os)
            .map(|native| {
                native
                    .classifier
                    .replace(ARCH_PLACEHOLDER, environment.arch.bitness())
            })
    }

    /// The native file for `environment`, if the library has one for that system.
    #[must_use]
    pub fn native_artifact(&self, environment: &Environment) -> Option<&LibraryArtifact> {
        let classifier = self.native_classifier(environment)?;
        self.native_artifacts.get(&classifier)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::version::rules::Arch;

    fn artifact(path: &str) -> LibraryArtifact {
        LibraryArtifact {
            path: RelativePath::parse(path).unwrap(),
            url: format!("https://libraries.minecraft.net/{path}"),
            sha1: None,
            size: None,
        }
    }

    fn twitch_platform() -> Library {
        Library {
            coordinates: MavenCoordinates::parse("tv.twitch:twitch-platform:5.16").unwrap(),
            artifact: None,
            natives: vec![
                NativeClassifier {
                    os: OsName::Windows,
                    classifier: "natives-windows-${arch}".to_owned(),
                },
                NativeClassifier {
                    os: OsName::MacOs,
                    classifier: "natives-osx".to_owned(),
                },
            ],
            native_artifacts: BTreeMap::from([
                ("natives-windows-32".to_owned(), artifact("w32.jar")),
                ("natives-windows-64".to_owned(), artifact("w64.jar")),
                ("natives-osx".to_owned(), artifact("osx.jar")),
            ]),
            extract_excludes: vec!["META-INF/".to_owned()],
            rules: Vec::new(),
        }
    }

    #[test]
    fn replaces_the_arch_placeholder_with_the_bitness() {
        let library = twitch_platform();
        let x86 = Environment::new(OsName::Windows, Arch::X86);
        let x64 = Environment::new(OsName::Windows, Arch::X86_64);

        assert_eq!(
            library.native_artifact(&x86).unwrap().path.as_str(),
            "w32.jar"
        );
        assert_eq!(
            library.native_artifact(&x64).unwrap().path.as_str(),
            "w64.jar"
        );
    }

    #[test]
    fn has_no_native_file_for_a_system_it_does_not_list() {
        let linux = Environment::new(OsName::Linux, Arch::X86_64);
        assert_eq!(twitch_platform().native_artifact(&linux), None);
    }

    #[test]
    fn applies_everywhere_without_rules() {
        let linux = Environment::new(OsName::Linux, Arch::X86_64);
        assert!(twitch_platform().applies_to(&linux));
    }
}
