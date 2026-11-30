//! Rules about which hosts the launcher may contact.

/// Hosts that Infernales is allowed to contact. Everything else must be refused.
///
/// The list is closed on purpose: adding a host requires a recorded decision and an update to
/// the README (see `AGENTS.md`, section 10).
const OFFICIAL_HOSTS: &[&str] = &[
    "piston-meta.mojang.com",
    "piston-data.mojang.com",
    "launchermeta.mojang.com",
    "launcher.mojang.com",
    "libraries.minecraft.net",
    "resources.download.minecraft.net",
    "meta.fabricmc.net",
    "maven.fabricmc.net",
    "api.modrinth.com",
    "cdn.modrinth.com",
];

/// A closed list of hosts the launcher may talk to.
///
/// Matching is exact and case-insensitive: subdomains are **not** implicitly allowed.
///
/// # Examples
///
/// ```
/// use launcher_domain::network::AllowedHosts;
///
/// let allowed = AllowedHosts::official();
/// assert!(allowed.is_allowed("piston-meta.mojang.com"));
/// assert!(!allowed.is_allowed("evil.piston-meta.mojang.com"));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllowedHosts {
    hosts: Vec<String>,
}

impl AllowedHosts {
    /// The hosts documented in the README: Mojang, Fabric and Modrinth.
    #[must_use]
    pub fn official() -> Self {
        Self::from_hosts(OFFICIAL_HOSTS.iter().copied())
    }

    /// Builds a list from explicit hosts. Intended for tests and for composition roots.
    #[must_use]
    pub fn from_hosts<'a>(hosts: impl IntoIterator<Item = &'a str>) -> Self {
        Self {
            hosts: hosts.into_iter().map(str::to_ascii_lowercase).collect(),
        }
    }

    /// Whether `host` is on the list.
    #[must_use]
    pub fn is_allowed(&self, host: &str) -> bool {
        let host = host.to_ascii_lowercase();
        self.hosts.contains(&host)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_the_official_mojang_manifest_host() {
        assert!(AllowedHosts::official().is_allowed("piston-meta.mojang.com"));
    }

    #[test]
    fn allows_the_host_of_old_client_jars_but_not_its_subdomains() {
        let allowed = AllowedHosts::official();
        assert!(allowed.is_allowed("launcher.mojang.com"));
        assert!(!allowed.is_allowed("evil.launcher.mojang.com"));
        assert!(!allowed.is_allowed("launcher.mojang.com.evil.net"));
    }

    #[test]
    fn ignores_letter_case() {
        assert!(AllowedHosts::official().is_allowed("Piston-Meta.Mojang.COM"));
    }

    #[test]
    fn refuses_unknown_hosts() {
        assert!(!AllowedHosts::official().is_allowed("tracker.example.com"));
    }

    #[test]
    fn does_not_allow_subdomains_implicitly() {
        assert!(!AllowedHosts::official().is_allowed("evil.piston-meta.mojang.com"));
    }

    #[test]
    fn does_not_allow_lookalike_suffixes() {
        assert!(!AllowedHosts::official().is_allowed("piston-meta.mojang.com.evil.net"));
    }
}
