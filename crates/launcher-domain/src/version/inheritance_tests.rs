use std::collections::BTreeMap;

use super::*;
use crate::integrity::Sha1Hex;
use crate::version::VersionId;
use crate::version::arguments::Argument;
use crate::version::details::{Download, JavaRequirement};
use crate::version::maven::MavenCoordinates;

fn id(raw: &str) -> VersionId {
    VersionId::parse(raw).unwrap()
}

fn library(name: &str) -> Library {
    Library {
        coordinates: MavenCoordinates::parse(name).unwrap(),
        artifact: None,
        natives: Vec::new(),
        native_artifacts: BTreeMap::new(),
        extract_excludes: Vec::new(),
        rules: Vec::new(),
    }
}

fn names(details: &VersionDetails) -> Vec<String> {
    details
        .libraries
        .iter()
        .map(|library| library.coordinates.to_string())
        .collect()
}

fn plain(values: &[&str]) -> Vec<Argument> {
    values
        .iter()
        .map(|value| Argument::Plain((*value).to_owned()))
        .collect()
}

fn vanilla() -> VersionDetails {
    VersionDetails {
        id: id("1.20.1"),
        inherits_from: None,
        main_class: Some("net.minecraft.client.main.Main".to_owned()),
        java: Some(JavaRequirement {
            component: "java-runtime-gamma".to_owned(),
            major_version: 17,
        }),
        client: None,
        client_owner: None,
        asset_index: None,
        logging: None,
        libraries: vec![
            library("org.ow2.asm:asm:9.3"),
            library("com.mojang:brigadier:1.1.8"),
        ],
        arguments: Some(Arguments {
            format: ArgumentFormat::Modern,
            game: plain(&["--username", "${auth_player_name}"]),
            jvm: plain(&["-cp", "${classpath}"]),
        }),
    }
}

fn loader() -> VersionDetails {
    VersionDetails {
        id: id("fabric-loader-0.20.1-1.20.1"),
        inherits_from: Some(id("1.20.1")),
        main_class: Some("net.fabricmc.loader.impl.launch.knot.KnotClient".to_owned()),
        java: None,
        client: None,
        client_owner: None,
        asset_index: None,
        logging: None,
        libraries: vec![
            library("org.ow2.asm:asm:9.10.1"),
            library("net.fabricmc:fabric-loader:0.20.1"),
        ],
        arguments: Some(Arguments {
            format: ArgumentFormat::Modern,
            game: Vec::new(),
            jvm: plain(&["-DFabricMcEmu= net.minecraft.client.main.Main "]),
        }),
    }
}

#[test]
fn the_child_main_class_wins_and_missing_values_are_inherited() {
    let merged = merge(vanilla(), loader()).unwrap();

    assert_eq!(merged.id, id("fabric-loader-0.20.1-1.20.1"));
    assert_eq!(merged.inherits_from, None);
    assert_eq!(
        merged.main_class.as_deref(),
        Some("net.fabricmc.loader.impl.launch.knot.KnotClient")
    );
    assert_eq!(merged.java, vanilla().java);
}

#[test]
fn puts_child_libraries_first_and_drops_the_ones_it_replaces() {
    let merged = merge(vanilla(), loader()).unwrap();

    assert_eq!(
        names(&merged),
        [
            "org.ow2.asm:asm:9.10.1",
            "net.fabricmc:fabric-loader:0.20.1",
            "com.mojang:brigadier:1.1.8"
        ]
    );
}

#[test]
fn keeps_libraries_that_only_differ_in_classifier() {
    let mut parent = vanilla();
    parent.libraries = vec![library("org.lwjgl:lwjgl:3.3.1:natives-windows")];
    let mut child = loader();
    child.libraries = vec![library("org.lwjgl:lwjgl:3.3.2")];

    assert_eq!(
        names(&merge(parent, child).unwrap()),
        [
            "org.lwjgl:lwjgl:3.3.2",
            "org.lwjgl:lwjgl:3.3.1:natives-windows"
        ]
    );
}

#[test]
fn appends_child_arguments_after_the_parent_ones() {
    let merged = merge(vanilla(), loader()).unwrap();
    let arguments = merged.arguments.unwrap();

    assert_eq!(
        arguments.game,
        plain(&["--username", "${auth_player_name}"])
    );
    assert_eq!(
        arguments.jvm,
        plain(&[
            "-cp",
            "${classpath}",
            "-DFabricMcEmu= net.minecraft.client.main.Main "
        ])
    );
}

#[test]
fn legacy_child_arguments_replace_the_parent_ones() {
    let mut child = loader();
    child.arguments = Some(Arguments::from_legacy("--tweakClass a.B"));

    let merged = merge(vanilla(), child).unwrap();

    assert_eq!(
        merged.arguments,
        Some(Arguments::from_legacy("--tweakClass a.B"))
    );
}

#[test]
fn modern_child_arguments_extend_legacy_parent_ones() {
    let mut parent = vanilla();
    parent.arguments = Some(Arguments::from_legacy("--username ${auth_player_name}"));

    let merged = merge(parent, loader()).unwrap().arguments.unwrap();

    assert_eq!(merged.format, ArgumentFormat::Modern);
    assert_eq!(merged.game, plain(&["--username", "${auth_player_name}"]));
}

#[test]
fn keeps_the_parent_arguments_when_the_child_has_none() {
    let mut child = loader();
    child.arguments = None;

    assert_eq!(
        merge(vanilla(), child).unwrap().arguments,
        vanilla().arguments
    );
}

#[test]
fn keeps_the_grandparent_link_for_the_next_merge() {
    let mut parent = vanilla();
    parent.inherits_from = Some(id("base"));

    assert_eq!(
        merge(parent, loader()).unwrap().inherits_from,
        Some(id("base"))
    );
}

#[test]
fn refuses_a_parent_the_child_does_not_name() {
    let mut other = vanilla();
    other.id = id("1.21");

    assert_eq!(merge(other, loader()), Err(MergeError::NotTheParent));
    assert_eq!(merge(vanilla(), vanilla()), Err(MergeError::NotTheParent));
}

fn download(url: &str) -> Download {
    Download {
        url: url.to_owned(),
        sha1: Sha1Hex::parse("0123456789abcdef0123456789abcdef01234567").unwrap(),
        size: 10,
    }
}

#[test]
fn a_child_without_a_client_plays_the_jar_of_its_parent() {
    let parent = VersionDetails {
        client: Some(download("https://example.invalid/1.20.1.jar")),
        ..vanilla()
    };

    let merged = merge(parent.clone(), loader()).unwrap();

    assert_eq!(merged.client, parent.client);
    assert_eq!(merged.client_owner, Some(id("1.20.1")));
}

#[test]
fn a_chain_keeps_the_version_that_holds_the_jar() {
    let parent = VersionDetails {
        client: Some(download("https://example.invalid/1.20.1.jar")),
        ..vanilla()
    };
    let middle = VersionDetails {
        id: id("middle"),
        inherits_from: Some(id("1.20.1")),
        ..loader()
    };
    let top = VersionDetails {
        id: id("top"),
        inherits_from: Some(id("middle")),
        ..loader()
    };

    let merged = merge(merge(parent, middle).unwrap(), top).unwrap();

    assert_eq!(merged.client_owner, Some(id("1.20.1")));
}

#[test]
fn a_child_with_its_own_client_keeps_it_in_its_own_folder() {
    let parent = VersionDetails {
        client: Some(download("https://example.invalid/1.20.1.jar")),
        ..vanilla()
    };
    let own = VersionDetails {
        client: Some(download("https://example.invalid/own.jar")),
        ..loader()
    };

    let merged = merge(parent, own).unwrap();

    assert_eq!(merged.client_owner, None);
}

#[test]
fn nobody_holds_a_jar_when_no_version_has_one() {
    let merged = merge(vanilla(), loader()).unwrap();

    assert_eq!(merged.client, None);
    assert_eq!(merged.client_owner, None);
}
