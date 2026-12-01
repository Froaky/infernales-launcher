use std::collections::BTreeMap;

use super::*;
use crate::install::assets::AssetObject;
use crate::version::VersionId;
use crate::version::arguments::Arguments;
use crate::version::details::{AssetIndexRef, JavaRequirement, LoggingConfig};
use crate::version::library::{Library, NativeClassifier};
use crate::version::maven::MavenCoordinates;
use crate::version::rules::{Arch, OsName, Rule, RuleAction};

const HASH_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const HASH_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

fn sha1(raw: &str) -> Sha1Hex {
    Sha1Hex::parse(raw).unwrap()
}

fn download(url: &str) -> Download {
    Download {
        url: url.to_owned(),
        sha1: sha1(HASH_A),
        size: 10,
    }
}

fn artifact(path: &str, sha1: Option<Sha1Hex>) -> LibraryArtifact {
    LibraryArtifact {
        path: RelativePath::parse(path).unwrap(),
        url: format!("https://maven.example/{path}"),
        sha1,
        size: sha1.map(|_| 5),
    }
}

fn library(name: &str, artifact: Option<LibraryArtifact>) -> Library {
    Library {
        coordinates: MavenCoordinates::parse(name).unwrap(),
        artifact,
        natives: Vec::new(),
        native_artifacts: BTreeMap::new(),
        extract_excludes: Vec::new(),
        rules: Vec::new(),
    }
}

fn version(libraries: Vec<Library>) -> ResolvedVersion {
    ResolvedVersion {
        id: VersionId::parse("1.7.10").unwrap(),
        main_class: "net.minecraft.client.main.Main".to_owned(),
        java: JavaRequirement::legacy(),
        client: Some(download("https://piston-data.mojang.com/client.jar")),
        client_version: VersionId::parse("1.7.10").unwrap(),
        asset_index: Some(AssetIndexRef {
            id: "1.7.10".to_owned(),
            download: download("https://piston-meta.mojang.com/1.7.10.json"),
        }),
        logging: Some(LoggingConfig {
            argument: "-Dlog4j.configurationFile=${path}".to_owned(),
            file_id: "client-1.7.xml".to_owned(),
            download: download("https://piston-data.mojang.com/client-1.7.xml"),
        }),
        libraries,
        arguments: Arguments::empty(),
    }
}

fn windows() -> Environment {
    Environment::new(OsName::Windows, Arch::X86_64)
}

fn destinations(plan: &InstallPlan) -> Vec<&str> {
    plan.files()
        .iter()
        .map(|file| file.destination.as_str())
        .collect()
}

#[test]
fn plans_the_client_the_libraries_the_index_and_the_logging_file() {
    let libraries = vec![library(
        "a:a:1",
        Some(artifact("a/a/1/a-1.jar", Some(sha1(HASH_B)))),
    )];

    let plan = InstallPlan::for_version(&version(libraries), &windows()).unwrap();

    assert_eq!(
        destinations(&plan),
        [
            "shared/versions/1.7.10/1.7.10.jar",
            "shared/libraries/a/a/1/a-1.jar",
            "shared/assets/indexes/1.7.10.json",
            "shared/assets/log_configs/client-1.7.xml",
        ]
    );
    let library = &plan.files()[1];
    assert_eq!(library.kind, FileKind::Library);
    assert_eq!(library.hash, ExpectedHash::Published(sha1(HASH_B)));
    assert_eq!(library.size, Some(5));
}

#[test]
fn skips_libraries_that_do_not_apply_to_the_system() {
    let mut linux_only = library("l:l:1", Some(artifact("l/l/1/l-1.jar", Some(sha1(HASH_B)))));
    linux_only.rules = vec![Rule {
        action: RuleAction::Allow,
        os: Some(crate::version::rules::OsCondition {
            name: Some(OsName::Linux),
            ..Default::default()
        }),
        features: BTreeMap::new(),
    }];

    let plan = InstallPlan::for_version(&version(vec![linux_only]), &windows()).unwrap();

    assert!(!destinations(&plan).contains(&"shared/libraries/l/l/1/l-1.jar"));
}

#[test]
fn plans_the_native_archive_of_the_system_as_a_file() {
    let mut platform = library("p:p:1", None);
    platform.natives = vec![NativeClassifier {
        os: OsName::Windows,
        classifier: "natives-windows".to_owned(),
    }];
    platform.native_artifacts = BTreeMap::from([
        (
            "natives-windows".to_owned(),
            artifact("p/p/1/p-1-natives-windows.jar", Some(sha1(HASH_B))),
        ),
        (
            "natives-linux".to_owned(),
            artifact("p/p/1/p-1-natives-linux.jar", Some(sha1(HASH_B))),
        ),
    ]);

    let plan = InstallPlan::for_version(&version(vec![platform]), &windows()).unwrap();

    let natives: Vec<&PlannedFile> = plan
        .files()
        .iter()
        .filter(|file| file.kind == FileKind::Native)
        .collect();
    assert_eq!(natives.len(), 1);
    assert_eq!(
        natives[0].destination.as_str(),
        "shared/libraries/p/p/1/p-1-natives-windows.jar"
    );
}

#[test]
fn reads_the_hash_of_an_unhashed_library_from_its_maven_checksum_file() {
    let fabric = library("f:f:1", Some(artifact("f/f/1/f-1.jar", None)));

    let plan = InstallPlan::for_version(&version(vec![fabric]), &windows()).unwrap();

    let file = &plan.files()[1];
    assert_eq!(
        file.hash,
        ExpectedHash::MavenChecksum {
            url: "https://maven.example/f/f/1/f-1.jar.sha1".to_owned()
        }
    );
    assert_eq!(file.size, None);
}

#[test]
fn plans_a_file_only_once_when_two_entries_share_a_destination() {
    let first = library("a:a:1", Some(artifact("a/a/1/a-1.jar", Some(sha1(HASH_B)))));
    let repeated = library("a:a:1", Some(artifact("a/a/1/a-1.jar", Some(sha1(HASH_B)))));

    let plan = InstallPlan::for_version(&version(vec![first, repeated]), &windows()).unwrap();

    assert_eq!(plan.files().len(), 4);
}

#[test]
fn adds_each_asset_object_once_with_its_url_and_size() {
    let object = AssetObject {
        hash: sha1(HASH_B),
        size: 42,
    };
    let index = AssetIndex {
        objects: vec![object, object],
        ..AssetIndex::default()
    };

    let plan = InstallPlan::for_version(&version(Vec::new()), &windows())
        .unwrap()
        .with_assets(&index)
        .unwrap();

    let objects: Vec<&PlannedFile> = plan
        .files()
        .iter()
        .filter(|file| file.kind == FileKind::AssetObject)
        .collect();
    assert_eq!(objects.len(), 1);
    assert_eq!(
        objects[0].url,
        format!("https://resources.download.minecraft.net/bb/{HASH_B}")
    );
    assert_eq!(
        objects[0].destination.as_str(),
        format!("shared/assets/objects/bb/{HASH_B}")
    );
    assert_eq!(objects[0].size, Some(42));
}

#[test]
fn finds_the_asset_index_file() {
    let plan = InstallPlan::for_version(&version(Vec::new()), &windows()).unwrap();

    let index = plan.asset_index_file().unwrap();

    assert_eq!(
        index.destination.as_str(),
        "shared/assets/indexes/1.7.10.json"
    );
}

#[test]
fn refuses_a_version_whose_id_would_leave_the_versions_folder() {
    let mut evil = version(Vec::new());
    evil.client_version = VersionId::parse("../../outside").unwrap();

    assert!(InstallPlan::for_version(&evil, &windows()).is_err());
}

#[test]
fn plans_nothing_for_a_version_without_files() {
    let mut bare = version(Vec::new());
    bare.client = None;
    bare.asset_index = None;
    bare.logging = None;

    let plan = InstallPlan::for_version(&bare, &windows()).unwrap();

    assert_eq!(plan.files(), &[]);
    assert_eq!(plan.asset_index_file(), None);
}

#[test]
fn plans_the_client_jar_in_the_folder_of_the_version_it_came_from() {
    let profile = ResolvedVersion {
        id: VersionId::parse("fabric-loader-0.20.1-1.7.10").unwrap(),
        ..version(Vec::new())
    };

    let plan = InstallPlan::for_version(&profile, &windows()).unwrap();

    assert_eq!(destinations(&plan)[0], "shared/versions/1.7.10/1.7.10.jar");
}
