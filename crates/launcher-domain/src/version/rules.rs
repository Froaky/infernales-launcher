//! Mojang's `rules`: conditions that enable a library or an argument on some systems only.
//!
//! The evaluation mirrors the official launcher: with no rules something is allowed; with rules
//! it starts as not allowed, every rule that applies sets the outcome from its action, and the
//! last applying rule wins.

use std::collections::{BTreeMap, BTreeSet};

/// What a rule does when it applies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleAction {
    /// Enables the guarded item.
    Allow,
    /// Disables the guarded item.
    Disallow,
}

/// An operating system family, as Mojang names it (`windows`, `osx`, `linux`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OsName {
    /// Microsoft Windows.
    Windows,
    /// Apple macOS (`osx` in Mojang's files).
    MacOs,
    /// Linux.
    Linux,
    /// Any other name. A rule that names it never matches the three families above.
    Other(String),
}

impl OsName {
    /// Maps Mojang's spelling. Unknown names are kept as [`OsName::Other`].
    #[must_use]
    pub fn from_mojang(name: &str) -> Self {
        match name {
            "windows" => Self::Windows,
            "osx" => Self::MacOs,
            "linux" => Self::Linux,
            other => Self::Other(other.to_owned()),
        }
    }

    /// Maps Rust's `std::env::consts::OS` spelling (`windows`, `macos`, `linux`).
    #[must_use]
    pub fn from_rust_target(os: &str) -> Self {
        match os {
            "macos" => Self::MacOs,
            other => Self::from_mojang(other),
        }
    }
}

/// A processor architecture.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Arch {
    /// 32-bit x86 (`x86` in Mojang's files).
    X86,
    /// 64-bit x86.
    X86_64,
    /// 64-bit ARM.
    Arm64,
    /// Any other name.
    Other(String),
}

impl Arch {
    /// Maps Mojang's and Rust's spellings (`x86`, `x86_64`, `amd64`, `aarch64`, `arm64`).
    #[must_use]
    pub fn from_name(name: &str) -> Self {
        match name {
            "x86" => Self::X86,
            "x86_64" | "amd64" => Self::X86_64,
            "aarch64" | "arm64" => Self::Arm64,
            other => Self::Other(other.to_owned()),
        }
    }

    /// The value of Mojang's `${arch}` placeholder in native classifiers: `32` or `64`.
    #[must_use]
    pub fn bitness(&self) -> &'static str {
        match self {
            Self::X86 => "32",
            Self::X86_64 | Self::Arm64 | Self::Other(_) => "64",
        }
    }
}

/// A pattern for the operating system version, such as `^10\.`.
///
/// Mojang writes these as regular expressions. Only an anchored literal prefix is supported
/// (`^` followed by plain characters, where `\.` stands for a dot), which covers every pattern
/// in the official files. Any other pattern never matches, so the rule does not apply: the
/// result is conservative instead of guessed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OsVersionPattern(String);

impl OsVersionPattern {
    /// Wraps the raw pattern as written in the version file.
    #[must_use]
    pub fn new(raw: &str) -> Self {
        Self(raw.to_owned())
    }

    /// Whether `version` matches. Unsupported patterns never match.
    #[must_use]
    pub fn matches(&self, version: &str) -> bool {
        literal_prefix(&self.0).is_some_and(|prefix| version.starts_with(&prefix))
    }
}

const REGEX_METACHARACTERS: &str = ".^$*+?()[]{}|";

/// The literal prefix of an anchored pattern, or `None` when the pattern is not that simple.
fn literal_prefix(pattern: &str) -> Option<String> {
    let mut characters = pattern.strip_prefix('^')?.chars();
    let mut prefix = String::new();
    while let Some(character) = characters.next() {
        if character == '\\' {
            let escaped = characters.next()?;
            if !REGEX_METACHARACTERS.contains(escaped) && escaped != '\\' {
                return None;
            }
            prefix.push(escaped);
        } else if REGEX_METACHARACTERS.contains(character) {
            return None;
        } else {
            prefix.push(character);
        }
    }
    Some(prefix)
}

/// The operating system part of a rule. Every field that is present must match.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OsCondition {
    /// Required system family.
    pub name: Option<OsName>,
    /// Required architecture.
    pub arch: Option<Arch>,
    /// Required system version.
    pub version: Option<OsVersionPattern>,
}

/// One rule of a `rules` list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    /// What happens when the rule applies.
    pub action: RuleAction,
    /// System condition, if any.
    pub os: Option<OsCondition>,
    /// Feature conditions: each named feature must be enabled (`true`) or not (`false`).
    ///
    /// Feature names are open on purpose (`is_demo_user`, `has_custom_resolution`, and new
    /// ones Mojang adds), so they are plain strings.
    pub features: BTreeMap<String, bool>,
}

/// The system and launch options rules are evaluated against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Environment {
    /// System family.
    pub os: OsName,
    /// Processor architecture.
    pub arch: Arch,
    /// System version (for example `10.0`), when known. Version conditions never match
    /// without it.
    pub os_version: Option<String>,
    /// Enabled launch features, such as `has_custom_resolution`.
    pub features: BTreeSet<String>,
}

impl Environment {
    /// An environment with no known system version and no enabled features.
    #[must_use]
    pub fn new(os: OsName, arch: Arch) -> Self {
        Self {
            os,
            arch,
            os_version: None,
            features: BTreeSet::new(),
        }
    }
}

impl Rule {
    /// Whether every condition of the rule holds in `environment`.
    #[must_use]
    pub fn applies_to(&self, environment: &Environment) -> bool {
        let os_matches = self
            .os
            .as_ref()
            .is_none_or(|condition| condition.matches(environment));
        let features_match = self
            .features
            .iter()
            .all(|(name, wanted)| environment.features.contains(name) == *wanted);
        os_matches && features_match
    }
}

impl OsCondition {
    fn matches(&self, environment: &Environment) -> bool {
        let name_matches = self
            .name
            .as_ref()
            .is_none_or(|name| *name == environment.os);
        let arch_matches = self
            .arch
            .as_ref()
            .is_none_or(|arch| *arch == environment.arch);
        let version_matches = self.version.as_ref().is_none_or(|pattern| {
            environment
                .os_version
                .as_deref()
                .is_some_and(|version| pattern.matches(version))
        });
        name_matches && arch_matches && version_matches
    }
}

/// Evaluates a `rules` list exactly like the official launcher.
///
/// # Examples
///
/// ```
/// use launcher_domain::version::rules::{
///     is_allowed, Arch, Environment, OsCondition, OsName, Rule, RuleAction,
/// };
///
/// let only_windows = [Rule {
///     action: RuleAction::Allow,
///     os: Some(OsCondition { name: Some(OsName::Windows), ..OsCondition::default() }),
///     features: Default::default(),
/// }];
/// assert!(is_allowed(&only_windows, &Environment::new(OsName::Windows, Arch::X86_64)));
/// assert!(!is_allowed(&only_windows, &Environment::new(OsName::Linux, Arch::X86_64)));
/// assert!(is_allowed(&[], &Environment::new(OsName::Linux, Arch::X86_64)));
/// ```
#[must_use]
pub fn is_allowed(rules: &[Rule], environment: &Environment) -> bool {
    if rules.is_empty() {
        return true;
    }
    // The last applying rule decides, so the search starts from the end.
    rules
        .iter()
        .rev()
        .find(|rule| rule.applies_to(environment))
        .is_some_and(|rule| rule.action == RuleAction::Allow)
}

#[cfg(test)]
#[path = "rules_tests.rs"]
mod tests;
