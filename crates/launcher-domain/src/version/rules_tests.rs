use super::*;

fn windows() -> Environment {
    Environment::new(OsName::Windows, Arch::X86_64)
}

fn linux() -> Environment {
    Environment::new(OsName::Linux, Arch::X86_64)
}

fn allow() -> Rule {
    Rule {
        action: RuleAction::Allow,
        os: None,
        features: BTreeMap::new(),
    }
}

fn on_os(action: RuleAction, name: OsName) -> Rule {
    Rule {
        action,
        os: Some(OsCondition {
            name: Some(name),
            ..OsCondition::default()
        }),
        features: BTreeMap::new(),
    }
}

fn with_feature(name: &str, wanted: bool) -> Rule {
    Rule {
        features: BTreeMap::from([(name.to_owned(), wanted)]),
        ..allow()
    }
}

fn on_windows_version(pattern: &str) -> Rule {
    Rule {
        os: Some(OsCondition {
            name: Some(OsName::Windows),
            version: Some(OsVersionPattern::new(pattern)),
            ..OsCondition::default()
        }),
        ..allow()
    }
}

#[test]
fn allows_when_there_are_no_rules() {
    assert!(is_allowed(&[], &linux()));
}

#[test]
fn refuses_when_no_rule_applies() {
    let rules = [on_os(RuleAction::Allow, OsName::MacOs)];
    assert!(!is_allowed(&rules, &linux()));
}

#[test]
fn refuses_when_the_only_rule_is_a_disallow() {
    let rules = [on_os(RuleAction::Disallow, OsName::Linux)];
    assert!(!is_allowed(&rules, &linux()));
    assert!(!is_allowed(&rules, &windows()));
}

#[test]
fn the_last_applying_rule_wins() {
    let rules = [allow(), on_os(RuleAction::Disallow, OsName::MacOs)];
    assert!(is_allowed(&rules, &linux()));
    assert!(!is_allowed(
        &rules,
        &Environment::new(OsName::MacOs, Arch::Arm64)
    ));
}

#[test]
fn a_later_allow_overrides_an_earlier_disallow() {
    let rules = [on_os(RuleAction::Disallow, OsName::Windows), allow()];
    assert!(is_allowed(&rules, &windows()));
}

#[test]
fn an_empty_rule_always_applies() {
    assert!(is_allowed(&[allow()], &windows()));
}

#[test]
fn matches_the_architecture() {
    let rule = Rule {
        os: Some(OsCondition {
            arch: Some(Arch::X86),
            ..OsCondition::default()
        }),
        ..allow()
    };
    assert!(!is_allowed(std::slice::from_ref(&rule), &windows()));
    assert!(is_allowed(
        &[rule],
        &Environment::new(OsName::Windows, Arch::X86)
    ));
}

#[test]
fn requires_enabled_features() {
    let rules = [with_feature("has_custom_resolution", true)];
    let mut environment = linux();
    assert!(!is_allowed(&rules, &environment));

    environment
        .features
        .insert("has_custom_resolution".to_owned());
    assert!(is_allowed(&rules, &environment));
}

#[test]
fn can_require_a_disabled_feature() {
    let rules = [with_feature("is_demo_user", false)];
    let mut environment = linux();
    assert!(is_allowed(&rules, &environment));

    environment.features.insert("is_demo_user".to_owned());
    assert!(!is_allowed(&rules, &environment));
}

#[test]
fn unknown_features_are_treated_as_disabled() {
    let rules = [with_feature("is_some_future_feature", true)];
    assert!(!is_allowed(&rules, &linux()));
}

#[test]
fn matches_an_anchored_version_prefix() {
    let rules = [on_windows_version(r"^10\.")];
    let mut environment = windows();
    environment.os_version = Some("10.0".to_owned());
    assert!(is_allowed(&rules, &environment));

    environment.os_version = Some("6.1".to_owned());
    assert!(!is_allowed(&rules, &environment));
}

#[test]
fn a_version_condition_never_matches_without_a_known_version() {
    let rules = [on_windows_version(r"^10\.")];
    assert!(!is_allowed(&rules, &windows()));
}

#[test]
fn unsupported_version_patterns_never_match() {
    for pattern in [r"^10\.5\.\d$", "10", "^1(0|1)", "^10.", r"^10\w"] {
        let version = OsVersionPattern::new(pattern);
        assert!(!version.matches("10.5.1"), "pattern {pattern}");
    }
}

#[test]
fn a_bare_anchor_matches_every_version() {
    assert!(OsVersionPattern::new("^").matches("6.1"));
}

#[test]
fn maps_mojang_and_rust_system_names() {
    assert_eq!(OsName::from_mojang("osx"), OsName::MacOs);
    assert_eq!(OsName::from_rust_target("macos"), OsName::MacOs);
    assert_eq!(OsName::from_rust_target("windows"), OsName::Windows);
    assert_eq!(
        OsName::from_mojang("freebsd"),
        OsName::Other("freebsd".to_owned())
    );
}

#[test]
fn maps_architecture_names_and_bitness() {
    assert_eq!(Arch::from_name("aarch64"), Arch::Arm64);
    assert_eq!(Arch::from_name("amd64"), Arch::X86_64);
    assert_eq!(Arch::X86.bitness(), "32");
    assert_eq!(Arch::X86_64.bitness(), "64");
}
