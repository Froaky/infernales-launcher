//! The content of one version file, and the complete version once inheritance is resolved.

use crate::integrity::Sha1Hex;

use super::VersionId;
use super::arguments::Arguments;
use super::library::Library;
use super::rules::Environment;

/// Runtime component used when a version does not say which Java it needs.
const LEGACY_JAVA_COMPONENT: &str = "jre-legacy";
/// Java version used when a version does not say which Java it needs.
const LEGACY_JAVA_MAJOR_VERSION: u32 = 8;

/// A file with a published address, hash and size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Download {
    /// Download address. Kept as data: it is checked against the allowed hosts when used.
    pub url: String,
    /// Expected SHA-1 digest.
    pub sha1: Sha1Hex,
    /// Expected size in bytes.
    pub size: u64,
}

/// The Java runtime a version needs (`javaVersion`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JavaRequirement {
    /// Mojang's runtime component, such as `java-runtime-delta`.
    pub component: String,
    /// Major Java version, such as `21`.
    pub major_version: u32,
}

impl JavaRequirement {
    /// The requirement of old versions that predate `javaVersion`: Java 8.
    #[must_use]
    pub fn legacy() -> Self {
        Self {
            component: LEGACY_JAVA_COMPONENT.to_owned(),
            major_version: LEGACY_JAVA_MAJOR_VERSION,
        }
    }
}

/// The asset index a version uses (`assetIndex`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetIndexRef {
    /// Index identifier, such as `1.12` or `17`.
    pub id: String,
    /// Where the index file comes from.
    pub download: Download,
}

/// The client logging configuration (`logging.client`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoggingConfig {
    /// JVM argument that points to the file, with a `${path}` placeholder.
    pub argument: String,
    /// Configuration file name.
    pub file_id: String,
    /// Where the configuration file comes from.
    pub download: Download,
}

/// The content of a single version file, before inheritance is resolved.
///
/// A file that inherits from another (`inheritsFrom`, typical of mod loader profiles) can omit
/// almost everything, so most fields are optional here. [`ResolvedVersion`] is the complete
/// form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionDetails {
    /// Version identifier.
    pub id: VersionId,
    /// The version this one builds on, if any.
    pub inherits_from: Option<VersionId>,
    /// Entry point of the game.
    pub main_class: Option<String>,
    /// Required Java runtime.
    pub java: Option<JavaRequirement>,
    /// The client jar.
    pub client: Option<Download>,
    /// The version whose folder holds the client jar, when it is not this one: set by
    /// inheritance, so a loader profile plays the jar of its game version instead of keeping
    /// a second copy.
    pub client_owner: Option<VersionId>,
    /// The asset index.
    pub asset_index: Option<AssetIndexRef>,
    /// Logging configuration.
    pub logging: Option<LoggingConfig>,
    /// Libraries, in classpath order.
    pub libraries: Vec<Library>,
    /// Game and JVM arguments.
    pub arguments: Option<Arguments>,
}

/// A version with its whole inheritance chain applied: everything needed to plan a launch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedVersion {
    /// Version identifier (of the most derived file).
    pub id: VersionId,
    /// Entry point of the game.
    pub main_class: String,
    /// Required Java runtime; [`JavaRequirement::legacy`] when no file says it.
    pub java: JavaRequirement,
    /// The client jar. Mod loader profiles always inherit it.
    pub client: Option<Download>,
    /// The version whose folder holds the client jar: this one, or the one it inherited the
    /// jar from.
    pub client_version: VersionId,
    /// The asset index.
    pub asset_index: Option<AssetIndexRef>,
    /// Logging configuration.
    pub logging: Option<LoggingConfig>,
    /// Libraries, in classpath order.
    pub libraries: Vec<Library>,
    /// Game and JVM arguments.
    pub arguments: Arguments,
}

impl ResolvedVersion {
    /// Completes `details`, which must not inherit from anything.
    ///
    /// # Errors
    /// [`IncompleteVersion::StillInherits`] when `details` names a parent, and
    /// [`IncompleteVersion::MissingMainClass`] when no main class is known.
    pub fn from_details(details: VersionDetails) -> Result<Self, IncompleteVersion> {
        if details.inherits_from.is_some() {
            return Err(IncompleteVersion::StillInherits);
        }
        let main_class = details
            .main_class
            .ok_or(IncompleteVersion::MissingMainClass)?;
        Ok(Self {
            client_version: details.client_owner.unwrap_or_else(|| details.id.clone()),
            id: details.id,
            main_class,
            java: details.java.unwrap_or_else(JavaRequirement::legacy),
            client: details.client,
            asset_index: details.asset_index,
            logging: details.logging,
            libraries: details.libraries,
            arguments: details.arguments.unwrap_or_else(Arguments::empty),
        })
    }

    /// The libraries used in `environment`, in classpath order.
    pub fn libraries_for<'a>(
        &'a self,
        environment: &'a Environment,
    ) -> impl Iterator<Item = &'a Library> {
        self.libraries
            .iter()
            .filter(|library| library.applies_to(environment))
    }
}

/// Why version details cannot be completed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum IncompleteVersion {
    /// The details still name a parent that has not been merged.
    #[error("the version still inherits from another version")]
    StillInherits,
    /// No file in the chain names the main class.
    #[error("the version does not name a main class")]
    MissingMainClass,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bare(id: &str) -> VersionDetails {
        VersionDetails {
            id: VersionId::parse(id).unwrap(),
            inherits_from: None,
            main_class: Some("net.minecraft.client.Minecraft".to_owned()),
            java: None,
            client: None,
            client_owner: None,
            asset_index: None,
            logging: None,
            libraries: Vec::new(),
            arguments: None,
        }
    }

    #[test]
    fn defaults_to_java_8_when_the_version_does_not_say() {
        let resolved = ResolvedVersion::from_details(bare("1.6.4")).unwrap();
        assert_eq!(resolved.java, JavaRequirement::legacy());
        assert_eq!(resolved.java.major_version, 8);
    }

    #[test]
    fn defaults_to_empty_modern_arguments() {
        let resolved = ResolvedVersion::from_details(bare("1.6.4")).unwrap();
        assert_eq!(resolved.arguments, Arguments::empty());
    }

    #[test]
    fn requires_a_main_class() {
        let details = VersionDetails {
            main_class: None,
            ..bare("x")
        };
        assert_eq!(
            ResolvedVersion::from_details(details),
            Err(IncompleteVersion::MissingMainClass)
        );
    }

    #[test]
    fn refuses_details_that_still_inherit() {
        let details = VersionDetails {
            inherits_from: Some(VersionId::parse("1.20.1").unwrap()),
            ..bare("fabric")
        };
        assert_eq!(
            ResolvedVersion::from_details(details),
            Err(IncompleteVersion::StillInherits)
        );
    }
}
