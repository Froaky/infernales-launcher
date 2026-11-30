//! Mojang's list of runtimes: which component is published for which platform.

use crate::version::details::Download;

use super::JavaPlatform;

/// One published runtime: a component for a platform, and where its manifest is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeRelease {
    /// Platform name, as Mojang writes it (`windows-x64`, `mac-os`, ...).
    pub platform: String,
    /// Component name (`jre-legacy`, `java-runtime-gamma`, ...).
    pub component: String,
    /// The manifest of its files, with its hash and size.
    pub manifest: Download,
}

/// Every runtime Mojang publishes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RuntimeListing {
    /// The published runtimes.
    pub releases: Vec<RuntimeRelease>,
}

impl RuntimeListing {
    /// The release of `component` for the first of `candidates` that has one.
    #[must_use]
    pub fn find(&self, component: &str, candidates: &[JavaPlatform]) -> Option<&RuntimeRelease> {
        candidates.iter().find_map(|platform| {
            self.releases.iter().find(|release| {
                release.platform == platform.mojang_name() && release.component == component
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrity::Sha1Hex;

    fn release(platform: &str, component: &str) -> RuntimeRelease {
        RuntimeRelease {
            platform: platform.to_owned(),
            component: component.to_owned(),
            manifest: Download {
                url: format!("https://piston-meta.mojang.com/{platform}/{component}.json"),
                sha1: Sha1Hex::parse("03828bb8455f3cef94869286a0d941dd16933239").unwrap(),
                size: 1,
            },
        }
    }

    fn listing() -> RuntimeListing {
        RuntimeListing {
            releases: vec![
                release("mac-os", "jre-legacy"),
                release("mac-os", "java-runtime-gamma"),
                release("mac-os-arm64", "java-runtime-gamma"),
            ],
        }
    }

    #[test]
    fn prefers_the_first_candidate_that_publishes_the_component() {
        let candidates = [JavaPlatform::MacOsArm64, JavaPlatform::MacOs];
        let found = listing().find("java-runtime-gamma", &candidates).cloned();
        assert_eq!(found, Some(release("mac-os-arm64", "java-runtime-gamma")));
    }

    #[test]
    fn falls_back_to_a_later_candidate() {
        let candidates = [JavaPlatform::MacOsArm64, JavaPlatform::MacOs];
        let found = listing().find("jre-legacy", &candidates).cloned();
        assert_eq!(found, Some(release("mac-os", "jre-legacy")));
    }

    #[test]
    fn finds_nothing_for_an_unpublished_component_or_platform() {
        assert_eq!(listing().find("jre-legacy", &[JavaPlatform::Linux]), None);
        assert_eq!(listing().find("unknown", &[JavaPlatform::MacOs]), None);
    }
}
