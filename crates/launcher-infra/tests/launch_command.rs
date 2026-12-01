//! Launch commands built from the real version files, for Windows, Linux and macOS.

#![allow(
    clippy::unwrap_used,
    reason = "the fixtures are known to be valid; a failure must stop the test"
)]

mod support;

use launcher_app::accounts::offline_account;
use launcher_app::testing::InMemoryVersionSource;
use launcher_app::usecases::ResolveVersion;
use launcher_domain::account::PlayerName;
use launcher_domain::install::assets::AssetLayout;
use launcher_domain::launch::{
    DisplayMode, GameFolders, HostPath, JvmArguments, LaunchCommand, LaunchRequest, LaunchSettings,
    Memory, build_launch_command, classpath_separator,
};
use launcher_domain::version::VersionId;
use launcher_domain::version::details::ResolvedVersion;
use launcher_domain::version::rules::{Environment, OsName};
use launcher_infra::hash::RustCryptoMd5;
use support::{FIXTURES, details, systems};

/// Every fixture with what it inherits from, the parent first.
const CHAINS: [&[&str]; 12] = [
    &["1.7.10"],
    &["1.8.9"],
    &["1.12.2"],
    &["1.16.5"],
    &["1.18.2"],
    &["1.19.4"],
    &["1.20.1"],
    &["1.20.6"],
    &["1.21.1"],
    &["26.3"],
    &["26.4-pre-2"],
    &["1.20.1", "fabric-loader-0.20.1-1.20.1"],
];

async fn resolve(chain: &[&str]) -> ResolvedVersion {
    let source = InMemoryVersionSource::with_versions(chain.iter().map(|id| details(id)));
    let requested = VersionId::parse(chain[chain.len() - 1]).unwrap();
    ResolveVersion::new(source)
        .execute(&requested)
        .await
        .unwrap()
}

fn data_folder(os: &OsName) -> &'static str {
    match os {
        OsName::Windows => r"C:\Users\steve\AppData\Roaming\Infernales",
        OsName::MacOs => "/Users/steve/Library/Application Support/Infernales",
        _ => "/home/steve/.local/share/infernales",
    }
}

fn command(version: &ResolvedVersion, environment: &Environment) -> LaunchCommand {
    let data = HostPath::new(data_folder(&environment.os), &environment.os);
    let folders = GameFolders {
        game: HostPath::new(
            format!("{}{}game", data.as_str(), data_separator(&environment.os)),
            &environment.os,
        ),
        data,
    };
    let account = offline_account(PlayerName::parse("Steve").unwrap(), &RustCryptoMd5);
    let settings = LaunchSettings {
        memory: Memory::default(),
        jvm_arguments: JvmArguments::default(),
        display: DisplayMode::GameDefault,
        launcher_version: "0.1.0".to_owned(),
    };
    build_launch_command(&LaunchRequest {
        version,
        environment,
        account: &account,
        folders: &folders,
        settings: &settings,
        asset_layout: AssetLayout::Hashed,
    })
    .unwrap()
}

fn data_separator(os: &OsName) -> char {
    launcher_domain::launch::path_separator(os)
}

fn value_after<'a>(command: &'a LaunchCommand, flag: &str) -> &'a str {
    let position = command.arguments.iter().position(|a| a == flag).unwrap();
    &command.arguments[position + 1]
}

#[tokio::test]
async fn every_fixture_builds_a_complete_command_on_every_system() {
    assert_eq!(CHAINS.len(), FIXTURES.len());
    for chain in CHAINS {
        let version = resolve(chain).await;
        for environment in systems() {
            let command = command(&version, &environment);
            let label = format!(
                "{} on {:?} {:?}",
                version.id, environment.os, environment.arch
            );
            check_complete(&command, &version, &environment, &label);
        }
    }
}

fn check_complete(
    command: &LaunchCommand,
    version: &ResolvedVersion,
    environment: &Environment,
    label: &str,
) {
    let os = &environment.os;
    assert!(
        command.arguments.iter().all(|a| !a.contains("${")),
        "{label}: a placeholder was left"
    );
    let java = match os {
        OsName::Windows => r"\bin\java.exe",
        OsName::MacOs => "/jre.bundle/Contents/Home/bin/java",
        _ => "/bin/java",
    };
    assert!(
        command.program.ends_with(java),
        "{label}: {}",
        command.program
    );
    let classpath = value_after(command, "-cp");
    let client = format!("{0}{1}{0}.jar", version.client_version, data_separator(os));
    assert!(classpath.ends_with(&client), "{label}: client not last");
    assert!(classpath.contains(classpath_separator(os)), "{label}");
    check_order_and_flags(command, version, os, label);
}

fn check_order_and_flags(
    command: &LaunchCommand,
    version: &ResolvedVersion,
    os: &OsName,
    label: &str,
) {
    let main = command
        .arguments
        .iter()
        .position(|a| *a == version.main_class)
        .unwrap();
    assert!(
        command.arguments[..main].contains(&"-Xmx2048M".to_owned()),
        "{label}"
    );
    assert!(
        command.arguments[main - 1].starts_with("-Dlog4j.configurationFile="),
        "{label}"
    );
    assert_eq!(value_after(command, "--username"), "Steve", "{label}");
    assert_eq!(value_after(command, "--uuid").len(), 32, "{label}");
    let has = |flag: &str| command.arguments.iter().any(|a| a.starts_with(flag));
    assert_eq!(has("-XstartOnFirstThread"), *os == OsName::MacOs, "{label}");
    assert_eq!(has("-XX:HeapDumpPath="), *os == OsName::Windows, "{label}");
    assert!(!has("-Dos.name="), "{label}: needs the system version");
    let hidden = command.printable_arguments();
    let token = command
        .arguments
        .iter()
        .position(|a| a == "--accessToken")
        .unwrap();
    assert_eq!(hidden[token + 1], "<hidden>", "{label}");
}

#[tokio::test]
async fn old_versions_get_the_default_jvm_arguments_and_no_native_archives() {
    for id in ["1.7.10", "1.12.2"] {
        let version = resolve(&[id]).await;
        let [windows, linux, ..] = systems();
        for environment in [windows, linux] {
            let command = command(&version, &environment);
            let natives = value_after(&command, "-cp");
            assert!(
                !natives.contains("natives"),
                "{id}: native archive on the classpath"
            );
            assert!(
                command.arguments[0].starts_with("-XX:HeapDumpPath=")
                    || command.arguments[0].starts_with("-Djava.library.path="),
                "{id}"
            );
        }
    }
    let version = resolve(&["1.7.10"]).await;
    let command = command(&version, &systems()[0]);
    assert_eq!(value_after(&command, "--userProperties"), "{}");
    assert_eq!(value_after(&command, "--assetIndex"), "1.7.10");
}

#[tokio::test]
async fn modern_versions_put_natives_of_this_system_on_the_classpath() {
    let version = resolve(&["1.20.1"]).await;
    let [windows, linux, ..] = systems();

    let on_windows = command(&version, &windows);
    let on_linux = command(&version, &linux);

    let classpath = value_after(&on_windows, "-cp");
    assert!(classpath.contains("lwjgl-3.3.1-natives-windows.jar"));
    assert!(!classpath.contains("natives-linux"));
    assert!(value_after(&on_linux, "-cp").contains("lwjgl-3.3.1-natives-linux.jar"));
    assert_eq!(value_after(&on_windows, "--version"), "1.20.1");
    assert_eq!(value_after(&on_windows, "--clientId"), "");
    assert!(
        !on_windows
            .arguments
            .iter()
            .any(|a| a.starts_with("--quickPlay"))
    );
}

#[tokio::test]
async fn version_26_3_splits_the_natives_folder_per_library() {
    let version = resolve(&["26.3"]).await;
    let [_, linux, ..] = systems();

    let command = command(&version, &linux);

    let natives = "/home/steve/.local/share/infernales/shared/versions/26.3/natives";
    assert!(
        command
            .arguments
            .contains(&format!("-Djava.library.path={natives}/java"))
    );
    assert!(command.arguments.contains(&format!(
        "-Dorg.lwjgl.system.SharedLibraryExtractPath={natives}/lwjgl"
    )));
    assert!(
        command
            .arguments
            .contains(&"--enable-native-access=ALL-UNNAMED".to_owned())
    );
    assert!(
        command
            .program
            .ends_with("runtimes/java-runtime-epsilon/bin/java")
    );
}

#[tokio::test]
async fn the_fabric_profile_launches_its_loader_over_the_game() {
    let version = resolve(&["1.20.1", "fabric-loader-0.20.1-1.20.1"]).await;
    let [windows, ..] = systems();

    let command = command(&version, &windows);

    assert!(
        command
            .arguments
            .contains(&"-DFabricMcEmu= net.minecraft.client.main.Main ".to_owned())
    );
    let classpath = value_after(&command, "-cp");
    assert!(classpath.contains("fabric-loader-0.20.1.jar"));
    // The profile plays the client jar of its game version: it has no copy of its own.
    assert!(classpath.ends_with(r"1.20.1\1.20.1.jar"));
    assert_eq!(
        value_after(&command, "--version"),
        "fabric-loader-0.20.1-1.20.1"
    );
}

/// The properties that keep "Multiplayer" on for the offline account of 1.16.5 (its authlib
/// reads the 401 of `/privileges` as "every privilege is off").
const OFFLINE_SERVICE_PROPERTIES: [&str; 4] = [
    "-Dminecraft.api.auth.host=https://authserver.mojang.com",
    "-Dminecraft.api.account.host=https://api.mojang.com",
    "-Dminecraft.api.session.host=https://sessionserver.mojang.com",
    "-Dminecraft.api.services.host=http://127.0.0.1:1",
];

#[tokio::test]
async fn version_1_16_5_keeps_multiplayer_on_for_the_offline_account_on_every_system() {
    let version = resolve(&["1.16.5"]).await;
    for environment in systems() {
        let command = command(&version, &environment);

        let position = command
            .arguments
            .iter()
            .position(|a| a == OFFLINE_SERVICE_PROPERTIES[0])
            .unwrap();
        assert_eq!(
            command.arguments[position..position + 4],
            OFFLINE_SERVICE_PROPERTIES,
            "{environment:?}"
        );
        let memory = command.arguments.iter().position(|a| a == "-Xmx2048M");
        assert!(Some(position) < memory, "before the memory");
        assert!(
            position + 4
                < command
                    .arguments
                    .iter()
                    .position(|a| a == "net.minecraft.client.main.Main")
                    .unwrap()
        );
    }
}

#[tokio::test]
async fn the_other_versions_of_the_matrix_get_no_service_property() {
    for id in [
        "1.8.9", "1.12.2", "1.18.2", "1.19.4", "1.20.1", "1.20.6", "1.21.1", "26.3",
    ] {
        let version = resolve(&[id]).await;
        for environment in systems() {
            let command = command(&version, &environment);

            assert!(
                !command
                    .arguments
                    .iter()
                    .any(|a| a.starts_with("-Dminecraft.api.")),
                "{id} on {environment:?}"
            );
        }
    }
}
