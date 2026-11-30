//! Real version files from Mojang and Fabric, parsed and evaluated on each system.
//!
//! The expected numbers were computed independently from the raw JSON with the rule algorithm
//! of the official launcher (see `fixtures/versions/README.md`).

#![allow(
    clippy::unwrap_used,
    reason = "the fixtures are known to be valid; a failure must stop the test"
)]

mod support;

use launcher_app::ports::Sha1Hasher;
use launcher_domain::version::arguments::ArgumentFormat;
use launcher_domain::version::details::ResolvedVersion;
use launcher_domain::version::rules::{Arch, Environment, OsName};
use launcher_infra::hash::RustCryptoSha1;
use support::{FIXTURES, details, systems};

/// What each Mojang fixture must resolve to.
struct Expected {
    id: &'static str,
    java: (&'static str, u32),
    asset_index: &'static str,
    format: ArgumentFormat,
    /// Libraries used on Windows x64, Linux x64, macOS x64 and macOS arm64.
    libraries: [usize; 4],
    /// Old-style native files (`natives` map) on the same four systems.
    native_files: [usize; 4],
    /// Game arguments on Linux with no features enabled.
    game_arguments: usize,
    /// JVM arguments on Windows x64 with an unknown system version.
    jvm_arguments: usize,
}

const EXPECTED: [Expected; 7] = [
    expected(
        "1.7.10",
        ("jre-legacy", 8),
        "1.7.10",
        ArgumentFormat::Legacy,
    )
    .systems([33, 31, 32, 32], [4, 2, 3, 3])
    .arguments(18, 0),
    expected("1.12.2", ("jre-legacy", 8), "1.12", ArgumentFormat::Legacy)
        .systems([34, 34, 36, 36], [3, 3, 3, 3])
        .arguments(18, 0),
    expected("1.16.5", ("jre-legacy", 8), "1.16", ArgumentFormat::Modern)
        .systems([41, 41, 43, 43], [8, 8, 8, 8])
        .arguments(18, 6),
    expected(
        "1.18.2",
        ("java-runtime-beta", 17),
        "1.18",
        ArgumentFormat::Modern,
    )
    .systems([44, 44, 46, 46], [8, 8, 8, 8])
    .arguments(22, 6),
    expected(
        "1.20.1",
        ("java-runtime-gamma", 17),
        "5",
        ArgumentFormat::Modern,
    )
    .systems([64, 52, 58, 58], [0, 0, 0, 0])
    .arguments(22, 9),
    expected(
        "26.3",
        ("java-runtime-epsilon", 25),
        "34",
        ArgumentFormat::Modern,
    )
    .systems([74, 66, 80, 80], [0, 0, 0, 0])
    .arguments(20, 13),
    expected(
        "26.4-pre-2",
        ("java-runtime-epsilon", 25),
        "36",
        ArgumentFormat::Modern,
    )
    .systems([75, 67, 81, 81], [0, 0, 0, 0])
    .arguments(20, 13),
];

const fn expected(
    id: &'static str,
    java: (&'static str, u32),
    asset_index: &'static str,
    format: ArgumentFormat,
) -> Expected {
    Expected {
        id,
        java,
        asset_index,
        format,
        libraries: [0; 4],
        native_files: [0; 4],
        game_arguments: 0,
        jvm_arguments: 0,
    }
}

impl Expected {
    const fn systems(self, libraries: [usize; 4], native_files: [usize; 4]) -> Self {
        Self {
            libraries,
            native_files,
            ..self
        }
    }

    const fn arguments(self, game_arguments: usize, jvm_arguments: usize) -> Self {
        Self {
            game_arguments,
            jvm_arguments,
            ..self
        }
    }
}

fn resolved(id: &str) -> ResolvedVersion {
    ResolvedVersion::from_details(details(id)).unwrap()
}

#[test]
fn every_fixture_matches_its_recorded_sha1() {
    for fixture in &FIXTURES {
        let actual = RustCryptoSha1.sha1(fixture.body.as_bytes()).to_string();
        assert_eq!(actual, fixture.sha1, "{}", fixture.id);
    }
}

#[test]
fn every_fixture_parses_with_its_own_id() {
    for fixture in &FIXTURES {
        assert_eq!(details(fixture.id).id.as_str(), fixture.id);
    }
}

#[test]
fn mojang_fixtures_resolve_to_the_expected_runtime_and_assets() {
    for expected in &EXPECTED {
        let version = resolved(expected.id);
        assert_eq!(version.main_class, "net.minecraft.client.main.Main");
        assert_eq!(
            (version.java.component.as_str(), version.java.major_version),
            expected.java,
            "{}",
            expected.id
        );
        let asset_index = version.asset_index.as_ref().unwrap();
        assert_eq!(asset_index.id, expected.asset_index, "{}", expected.id);
        assert!(version.client.is_some(), "{}", expected.id);
        assert!(version.logging.is_some(), "{}", expected.id);
    }
}

#[test]
fn libraries_are_selected_per_system() {
    for expected in &EXPECTED {
        let version = resolved(expected.id);
        for (index, environment) in systems().iter().enumerate() {
            let libraries: Vec<_> = version.libraries_for(environment).collect();
            let native_files = libraries
                .iter()
                .filter(|library| library.native_artifact(environment).is_some())
                .count();
            assert_eq!(
                (libraries.len(), native_files),
                (expected.libraries[index], expected.native_files[index]),
                "{} on {environment:?}",
                expected.id
            );
        }
    }
}

#[test]
fn arguments_keep_their_format_and_apply_per_system() {
    let [windows, linux, ..] = systems();
    for expected in &EXPECTED {
        let arguments = resolved(expected.id).arguments;
        assert_eq!(arguments.format, expected.format, "{}", expected.id);
        assert_eq!(
            arguments.game_for(&linux).len(),
            expected.game_arguments,
            "{}",
            expected.id
        );
        assert_eq!(
            arguments.jvm_for(&windows).len(),
            expected.jvm_arguments,
            "{}",
            expected.id
        );
    }
}

#[test]
fn old_natives_replace_the_arch_placeholder() {
    let version = resolved("1.7.10");
    let twitch = version
        .libraries
        .iter()
        .find(|library| library.coordinates.to_string() == "tv.twitch:twitch-platform:5.16")
        .unwrap();
    let windows_32 = Environment::new(OsName::Windows, Arch::X86);

    let native = twitch.native_artifact(&windows_32).unwrap();

    assert!(native.path.as_str().ends_with("natives-windows-32.jar"));
    assert_eq!(twitch.extract_excludes, ["META-INF/"]);
}

#[test]
fn the_windows_10_version_rule_needs_a_known_system_version() {
    let arguments = resolved("1.16.5").arguments;
    let mut windows_10 = Environment::new(OsName::Windows, Arch::X86_64);
    windows_10.os_version = Some("10.0".to_owned());

    let jvm = arguments.jvm_for(&windows_10);

    assert_eq!(jvm.len(), 8);
    assert!(jvm.contains(&"-Dos.name=Windows 10"));
}

#[test]
fn the_32_bit_rule_adds_its_jvm_arguments() {
    let arguments = resolved("26.3").arguments;
    let windows_32 = Environment::new(OsName::Windows, Arch::X86);

    let jvm = arguments.jvm_for(&windows_32);

    assert_eq!(jvm.len(), 16);
    assert!(jvm.contains(&"-Xss1M"));
}

#[test]
fn classifier_natives_are_separate_libraries_per_system() {
    let version = resolved("1.20.1");
    let [windows, linux, ..] = systems();
    let has = |environment: &Environment, name: &str| {
        version
            .libraries_for(environment)
            .any(|library| library.coordinates.to_string() == name)
    };

    assert!(has(&windows, "org.lwjgl:lwjgl:3.3.1:natives-windows"));
    assert!(!has(&linux, "org.lwjgl:lwjgl:3.3.1:natives-windows"));
    assert!(has(&linux, "org.lwjgl:lwjgl:3.3.1:natives-linux"));
}
