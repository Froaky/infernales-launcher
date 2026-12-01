use std::collections::BTreeMap;

use super::*;
use crate::account::PlayerName;
use crate::install::assets::AssetLayout;
use crate::integrity::Sha1Hex;
use crate::launch::{DisplayMode, HostPath, JvmArguments, Memory, Resolution};
use crate::relative_path::RelativePath;
use crate::version::VersionId;
use crate::version::details::{AssetIndexRef, Download, JavaRequirement, LoggingConfig};
use crate::version::library::{Library, LibraryArtifact, NativeClassifier};
use crate::version::maven::MavenCoordinates;
use crate::version::rules::{Arch, OsName, Rule, RuleAction};

const HASH: &str = "ed5d8789ed29872ea2ef1c348302b0c55e3f3468";
/// MD5 of `OfflinePlayer:Notch`.
const NOTCH_MD5: [u8; 16] = [
    0xb5, 0x0a, 0xd3, 0x85, 0x82, 0x9d, 0xa1, 0x41, 0xa2, 0x16, 0x7e, 0x7d, 0x75, 0x39, 0xba, 0x7f,
];

fn download() -> Download {
    Download {
        url: "https://piston-data.mojang.com/x".to_owned(),
        sha1: Sha1Hex::parse(HASH).unwrap(),
        size: 1,
    }
}

fn library(name: &str, path: &str) -> Library {
    Library {
        coordinates: MavenCoordinates::parse(name).unwrap(),
        artifact: Some(LibraryArtifact {
            path: RelativePath::parse(path).unwrap(),
            url: format!("https://libraries.minecraft.net/{path}"),
            sha1: None,
            size: None,
        }),
        natives: Vec::new(),
        native_artifacts: BTreeMap::new(),
        extract_excludes: Vec::new(),
        rules: Vec::new(),
    }
}

/// A library whose only file is a native archive of the old format.
fn native_only() -> Library {
    Library {
        artifact: None,
        natives: vec![NativeClassifier {
            os: OsName::Linux,
            classifier: "natives-linux".to_owned(),
        }],
        native_artifacts: BTreeMap::from([(
            "natives-linux".to_owned(),
            LibraryArtifact {
                path: RelativePath::parse("org/lwjgl/platform-natives-linux.jar").unwrap(),
                url: "https://libraries.minecraft.net/x.jar".to_owned(),
                sha1: None,
                size: None,
            },
        )]),
        ..library("org.lwjgl.lwjgl:lwjgl-platform:2.9.4", "unused")
    }
}

fn legacy_version() -> ResolvedVersion {
    ResolvedVersion {
        id: VersionId::parse("1.12.2").unwrap(),
        main_class: "net.minecraft.client.main.Main".to_owned(),
        java: JavaRequirement::legacy(),
        client: Some(download()),
        client_version: VersionId::parse("1.12.2").unwrap(),
        asset_index: Some(AssetIndexRef {
            id: "1.12".to_owned(),
            download: download(),
        }),
        logging: Some(LoggingConfig {
            argument: "-Dlog4j.configurationFile=${path}".to_owned(),
            file_id: "client-1.12.xml".to_owned(),
            download: download(),
        }),
        libraries: vec![
            library("com.mojang:a:1", "com/mojang/a/1/a-1.jar"),
            native_only(),
            library("com.mojang:a:1", "com/mojang/a/1/a-1.jar"),
        ],
        arguments: Arguments::from_legacy(
            "--username ${auth_player_name} --uuid ${auth_uuid} --accessToken ${auth_access_token} \
             --assetsDir ${assets_root} --assetIndex ${assets_index_name} --userType ${user_type}",
        ),
    }
}

fn account() -> OfflineAccount {
    OfflineAccount::from_digest(PlayerName::parse("Notch").unwrap(), NOTCH_MD5)
}

fn folders() -> GameFolders {
    GameFolders {
        data: HostPath::new("/data", &OsName::Linux),
        game: HostPath::new("/data/instances/Notch/game", &OsName::Linux),
    }
}

fn settings() -> LaunchSettings {
    LaunchSettings {
        memory: Memory::default(),
        jvm_arguments: JvmArguments::default(),
        display: DisplayMode::GameDefault,
        launcher_version: "0.1.0".to_owned(),
    }
}

fn window(width: u32, height: u32) -> DisplayMode {
    DisplayMode::Window(Resolution::new(width, height).unwrap())
}

fn build(
    version: &ResolvedVersion,
    settings: &LaunchSettings,
) -> Result<LaunchCommand, LaunchError> {
    build_with_layout(version, settings, AssetLayout::Hashed)
}

fn build_with_layout(
    version: &ResolvedVersion,
    settings: &LaunchSettings,
    asset_layout: AssetLayout,
) -> Result<LaunchCommand, LaunchError> {
    let linux = Environment::new(OsName::Linux, Arch::X86_64);
    let account = account();
    let folders = folders();
    build_launch_command(&LaunchRequest {
        version,
        environment: &linux,
        account: &account,
        folders: &folders,
        settings,
        asset_layout,
    })
}

#[test]
fn builds_an_old_format_command_with_the_default_jvm_arguments() {
    let command = build(&legacy_version(), &settings()).unwrap();

    assert_eq!(command.program, "/data/shared/runtimes/jre-legacy/bin/java");
    assert_eq!(command.working_directory, "/data/instances/Notch/game");
    assert_eq!(
        command.arguments,
        [
            "-Djava.library.path=/data/shared/versions/1.12.2/natives",
            "-Dminecraft.launcher.brand=infernales",
            "-Dminecraft.launcher.version=0.1.0",
            "-cp",
            "/data/shared/libraries/com/mojang/a/1/a-1.jar:/data/shared/versions/1.12.2/1.12.2.jar",
            "-Xmx2048M",
            "-Xms512M",
            "-Dlog4j.configurationFile=/data/shared/assets/log_configs/client-1.12.xml",
            "net.minecraft.client.main.Main",
            "--username",
            "Notch",
            "--uuid",
            "b50ad385829d3141a2167e7d7539ba7f",
            "--accessToken",
            "0",
            "--assetsDir",
            "/data/shared/assets",
            "--assetIndex",
            "1.12",
            "--userType",
            "legacy",
        ]
    );
}

#[test]
fn hides_the_access_token_when_shown() {
    let command = build(&legacy_version(), &settings()).unwrap();

    let printable = command.printable_arguments();

    let token = printable
        .iter()
        .position(|a| *a == "--accessToken")
        .unwrap();
    assert_eq!(printable[token + 1], "<hidden>");
    assert_eq!(command.arguments[token + 1], "0");
    assert_eq!(printable.iter().filter(|a| **a == "<hidden>").count(), 1);
}

#[test]
fn uses_the_jvm_arguments_of_a_modern_version_and_its_features() {
    let resolution_rule = Rule {
        action: RuleAction::Allow,
        os: None,
        features: BTreeMap::from([("has_custom_resolution".to_owned(), true)]),
    };
    let version = ResolvedVersion {
        arguments: Arguments {
            format: ArgumentFormat::Modern,
            game: vec![Argument::Conditional {
                rules: vec![resolution_rule],
                values: vec!["--width".to_owned(), "${resolution_width}".to_owned()],
            }],
            jvm: vec![
                Argument::Plain("-cp".to_owned()),
                Argument::Plain("${classpath}".to_owned()),
            ],
        },
        logging: None,
        ..legacy_version()
    };
    let without = build(&version, &settings()).unwrap();
    let with_size = LaunchSettings {
        display: window(854, 480),
        ..settings()
    };
    let with = build(&version, &with_size).unwrap();

    assert_eq!(without.arguments[0], "-cp");
    assert_eq!(&without.arguments[4..], ["net.minecraft.client.main.Main"]);
    assert_eq!(&with.arguments[5..], ["--width", "854"]);
}

#[test]
fn refuses_a_placeholder_without_a_value() {
    let version = ResolvedVersion {
        arguments: Arguments::from_legacy("--quickPlayPath ${quickPlayPath}"),
        ..legacy_version()
    };

    assert_eq!(
        build(&version, &settings()),
        Err(LaunchError::MissingVariable {
            name: "quickPlayPath".to_owned()
        })
    );
}

#[test]
fn refuses_the_asset_index_name_when_the_version_has_no_index() {
    let version = ResolvedVersion {
        asset_index: None,
        ..legacy_version()
    };

    assert_eq!(
        build(&version, &settings()),
        Err(LaunchError::MissingVariable {
            name: "assets_index_name".to_owned()
        })
    );
}

#[test]
fn puts_libraries_once_and_the_client_last_without_old_native_archives() {
    let linux = Environment::new(OsName::Linux, Arch::X86_64);

    let entries = classpath(&legacy_version(), &linux).unwrap();

    let entries: Vec<&str> = entries.iter().map(RelativePath::as_str).collect();
    assert_eq!(
        entries,
        [
            "shared/libraries/com/mojang/a/1/a-1.jar",
            "shared/versions/1.12.2/1.12.2.jar"
        ]
    );
}

#[test]
fn points_the_game_assets_of_a_virtual_index_to_its_copy_by_name() {
    let version = ResolvedVersion {
        arguments: Arguments::from_legacy("--assetsDir ${game_assets} --root ${assets_root}"),
        ..legacy_version()
    };

    let command = build_with_layout(&version, &settings(), AssetLayout::Virtual).unwrap();

    let game = &command.arguments[command.arguments.len() - 4..];
    assert_eq!(
        game,
        [
            "--assetsDir",
            "/data/shared/assets/virtual/1.12",
            "--root",
            "/data/shared/assets"
        ]
    );
}

#[test]
fn refuses_versions_that_keep_assets_in_the_game_folder() {
    assert_eq!(
        build_with_layout(&legacy_version(), &settings(), AssetLayout::MapToResources),
        Err(LaunchError::UnsupportedAssets)
    );
}

#[test]
fn adds_the_extra_jvm_arguments_after_the_memory_and_before_the_logging_argument() {
    let with_extra = LaunchSettings {
        jvm_arguments: JvmArguments::parse(["-XX:+UseG1GC", "-Dname=a b"]).unwrap(),
        ..settings()
    };

    let command = build(&legacy_version(), &with_extra).unwrap();
    let position = |wanted: &str| command.arguments.iter().position(|value| value == wanted);

    let memory = position("-Xms512M").unwrap();
    assert_eq!(position("-XX:+UseG1GC"), Some(memory + 1));
    assert_eq!(position("-Dname=a b"), Some(memory + 2));
    assert!(
        position("-Dlog4j.configurationFile=/data/shared/assets/log_configs/client-1.12.xml")
            > position("-Dname=a b")
    );
}

#[test]
fn keeps_an_extra_jvm_argument_with_a_placeholder_text_as_written() {
    let with_extra = LaunchSettings {
        jvm_arguments: JvmArguments::parse(["-Dnote=${auth_access_token}"]).unwrap(),
        ..settings()
    };

    let command = build(&legacy_version(), &with_extra).unwrap();

    assert!(
        command
            .arguments
            .contains(&"-Dnote=${auth_access_token}".to_owned())
    );
}

#[test]
fn adds_the_window_size_to_an_old_version_that_has_no_features() {
    let sized = LaunchSettings {
        display: window(1280, 720),
        ..settings()
    };

    let command = build(&legacy_version(), &sized).unwrap();

    assert_eq!(
        &command.arguments[command.arguments.len() - 4..],
        ["--width", "1280", "--height", "720"]
    );
}

#[test]
fn does_not_repeat_the_window_size_a_modern_version_already_adds() {
    let version = modern_version_with_both_sides();
    let sized = LaunchSettings {
        display: window(1280, 720),
        ..settings()
    };

    let command = build(&version, &sized).unwrap();
    let widths = command
        .arguments
        .iter()
        .filter(|value| *value == "--width")
        .count();

    assert_eq!(widths, 1);
    assert_eq!(
        &command.arguments[command.arguments.len() - 4..],
        ["--width", "1280", "--height", "720"]
    );
}

#[test]
fn adds_fullscreen_to_old_and_modern_versions() {
    let fullscreen = LaunchSettings {
        display: DisplayMode::Fullscreen,
        ..settings()
    };

    for version in [legacy_version(), modern_version_with_both_sides()] {
        let command = build(&version, &fullscreen).unwrap();
        assert_eq!(
            command.arguments.last().map(String::as_str),
            Some("--fullscreen")
        );
        assert!(!command.arguments.contains(&"--width".to_owned()));
    }
}

#[test]
fn adds_no_window_arguments_when_the_game_chooses() {
    let command = build(&legacy_version(), &settings()).unwrap();

    assert!(!command.arguments.contains(&"--width".to_owned()));
    assert!(!command.arguments.contains(&"--fullscreen".to_owned()));
}

fn modern_version_with_both_sides() -> ResolvedVersion {
    let resolution_rule = Rule {
        action: RuleAction::Allow,
        os: None,
        features: BTreeMap::from([("has_custom_resolution".to_owned(), true)]),
    };
    ResolvedVersion {
        arguments: Arguments {
            format: ArgumentFormat::Modern,
            game: vec![Argument::Conditional {
                rules: vec![resolution_rule],
                values: vec![
                    "--width".to_owned(),
                    "${resolution_width}".to_owned(),
                    "--height".to_owned(),
                    "${resolution_height}".to_owned(),
                ],
            }],
            jvm: vec![
                Argument::Plain("-cp".to_owned()),
                Argument::Plain("${classpath}".to_owned()),
            ],
        },
        logging: None,
        ..legacy_version()
    }
}

#[test]
fn puts_the_client_jar_of_the_version_a_profile_inherits_it_from() {
    let linux = Environment::new(OsName::Linux, Arch::X86_64);
    let profile = ResolvedVersion {
        id: VersionId::parse("fabric-loader-0.20.1-1.12.2").unwrap(),
        ..legacy_version()
    };

    let entries = classpath(&profile, &linux).unwrap();

    assert_eq!(
        entries.last().map(RelativePath::as_str),
        Some("shared/versions/1.12.2/1.12.2.jar")
    );
}
