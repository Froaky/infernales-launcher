use launcher_domain::version::arguments::{Argument, ArgumentFormat};
use launcher_domain::version::rules::{Arch, Environment, OsName};

use super::*;

const SHA: &str = "ed5d8789ed29872ea2ef1c348302b0c55e3f3468";

#[test]
fn parses_an_old_version_without_java_or_arguments_lists() {
    let body = r#"{
        "id": "1.6.4",
        "mainClass": "net.minecraft.client.main.Main",
        "minecraftArguments": "--username ${auth_player_name} --session ${auth_session}",
        "libraries": [],
        "someFutureField": { "anything": [1, 2, 3] }
    }"#;

    let details = parse_version_json(body).unwrap();

    assert_eq!(details.java, None);
    assert_eq!(details.client, None);
    let arguments = details.arguments.unwrap();
    assert_eq!(arguments.format, ArgumentFormat::Legacy);
    assert_eq!(arguments.game.len(), 4);
}

#[test]
fn derives_the_artifact_of_a_maven_only_library() {
    let body = format!(
        r#"{{ "id": "loader", "inheritsFrom": "1.20.1", "libraries": [
            {{ "name": "net.fabricmc:fabric-loader:0.20.1", "url": "https://maven.fabricmc.net/",
               "sha1": "{SHA}", "size": 10 }},
            {{ "name": "net.fabricmc:intermediary:1.20.1", "url": "https://maven.fabricmc.net" }},
            {{ "name": "org.example:legacy:1.0@zip" }}
        ] }}"#
    );

    let libraries = parse_version_json(&body).unwrap().libraries;

    let loader = libraries[0].artifact.as_ref().unwrap();
    assert_eq!(
        loader.url,
        "https://maven.fabricmc.net/net/fabricmc/fabric-loader/0.20.1/fabric-loader-0.20.1.jar"
    );
    assert_eq!(loader.sha1.unwrap().to_string(), SHA);
    assert_eq!(loader.size, Some(10));
    let intermediary = libraries[1].artifact.as_ref().unwrap();
    assert!(
        intermediary
            .url
            .starts_with("https://maven.fabricmc.net/net/")
    );
    assert_eq!(intermediary.sha1, None);
    let legacy = libraries[2].artifact.as_ref().unwrap();
    assert_eq!(
        legacy.url,
        "https://libraries.minecraft.net/org/example/legacy/1.0/legacy-1.0.zip"
    );
}

#[test]
fn accepts_unknown_features_and_single_or_listed_values() {
    let body = r#"{ "id": "x", "arguments": { "game": [
        "--demo",
        { "rules": [ { "action": "allow", "features": { "has_a_brand_new_feature": true } } ],
          "value": "--new" },
        { "rules": [ { "action": "allow", "os": { "name": "windows", "version": "^10\\." } } ],
          "value": ["-a", "-b"] }
    ] } }"#;

    let arguments = parse_version_json(body).unwrap().arguments.unwrap();

    assert_eq!(arguments.game.len(), 3);
    assert!(
        matches!(&arguments.game[2], Argument::Conditional { values, .. } if values.len() == 2)
    );
    let mut windows_10 = Environment::new(OsName::Windows, Arch::X86_64);
    windows_10.os_version = Some("10.0".to_owned());
    assert_eq!(arguments.game_for(&windows_10), ["--demo", "-a", "-b"]);
}

#[test]
fn reads_old_style_natives_and_extraction_rules() {
    let body = format!(
        r#"{{ "id": "x", "libraries": [ {{
            "name": "org.lwjgl.lwjgl:lwjgl-platform:2.9.1",
            "natives": {{ "linux": "natives-linux", "windows": "natives-windows" }},
            "extract": {{ "exclude": ["META-INF/"] }},
            "downloads": {{ "classifiers": {{
                "natives-windows": {{ "path": "a/b-natives-windows.jar", "url": "https://u/", "sha1": "{SHA}", "size": 1 }}
            }} }}
        }} ] }}"#
    );

    let library = &parse_version_json(&body).unwrap().libraries[0];

    assert_eq!(library.artifact, None);
    assert_eq!(library.extract_excludes, ["META-INF/"]);
    let windows = Environment::new(OsName::Windows, Arch::X86_64);
    let linux = Environment::new(OsName::Linux, Arch::X86_64);
    assert_eq!(
        library.native_artifact(&windows).unwrap().path.as_str(),
        "a/b-natives-windows.jar"
    );
    assert_eq!(library.native_artifact(&linux), None);
}

#[test]
fn rejects_unsafe_artifact_paths() {
    let body = r#"{ "id": "x", "libraries": [ { "name": "a:b:1",
        "downloads": { "artifact": { "path": "../../evil.jar", "url": "https://u" } } } ] }"#;

    assert_eq!(parse_version_json(body), Err(VersionJsonError::InvalidPath));
}

#[test]
fn rejects_invalid_coordinates_hashes_and_actions() {
    let coordinates = r#"{ "id": "x", "libraries": [ { "name": "only:two" } ] }"#;
    let hash = r#"{ "id": "x", "libraries": [ { "name": "a:b:1", "sha1": "zz" } ] }"#;
    let action = r#"{ "id": "x", "libraries": [ { "name": "a:b:1",
        "rules": [ { "action": "maybe" } ] } ] }"#;

    assert_eq!(
        parse_version_json(coordinates),
        Err(VersionJsonError::InvalidCoordinates)
    );
    assert_eq!(parse_version_json(hash), Err(VersionJsonError::InvalidHash));
    assert_eq!(
        parse_version_json(action),
        Err(VersionJsonError::UnknownRuleAction)
    );
}

#[test]
fn rejects_text_that_is_not_a_version_file() {
    assert_eq!(parse_version_json("<html>"), Err(VersionJsonError::Syntax));
    assert_eq!(parse_version_json("{}"), Err(VersionJsonError::Syntax));
    assert_eq!(
        parse_version_json(r#"{ "id": " " }"#),
        Err(VersionJsonError::InvalidVersionId)
    );
}
