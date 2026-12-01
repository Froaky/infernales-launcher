//! Installation plans built from real version files.
//!
//! The expected counts were computed independently from the raw JSON with a separate script
//! that applies the official launcher's rule algorithm and removes repeated paths.

#![allow(
    clippy::unwrap_used,
    reason = "the fixtures are known to be valid; a failure must stop the test"
)]

mod support;

use std::collections::HashSet;

use launcher_app::testing::InMemoryVersionSource;
use launcher_app::usecases::ResolveVersion;
use launcher_domain::install::plan::{ExpectedHash, FileKind, InstallPlan};
use launcher_domain::network::AllowedHosts;
use launcher_domain::version::VersionId;
use launcher_domain::version::details::ResolvedVersion;
use launcher_domain::version::rules::Environment;
use launcher_infra::http::ensure_allowed_url;
use support::{details, systems};

async fn resolve(ids: &[&str]) -> ResolvedVersion {
    let source = InMemoryVersionSource::with_versions(ids.iter().map(|id| details(id)));
    let requested = VersionId::parse(ids[ids.len() - 1]).unwrap();
    ResolveVersion::new(source)
        .execute(&requested)
        .await
        .unwrap()
}

/// Files of each kind: client, libraries, natives, index, logging configuration.
fn count_by_kind(plan: &InstallPlan) -> [usize; 5] {
    let count = |kind| plan.files().iter().filter(|file| file.kind == kind).count();
    [
        count(FileKind::Client),
        count(FileKind::Library),
        count(FileKind::Native),
        count(FileKind::AssetIndex),
        count(FileKind::LogConfig),
    ]
}

fn plan_for(version: &ResolvedVersion, system: &Environment) -> InstallPlan {
    InstallPlan::for_version(version, system).unwrap()
}

#[tokio::test]
async fn plans_1_7_10_with_old_style_native_archives() {
    let version = resolve(&["1.7.10"]).await;
    let [windows, linux, mac, mac_arm] = systems();

    assert_eq!(
        count_by_kind(&plan_for(&version, &windows)),
        [1, 29, 4, 1, 1]
    );
    assert_eq!(count_by_kind(&plan_for(&version, &linux)), [1, 29, 2, 1, 1]);
    assert_eq!(count_by_kind(&plan_for(&version, &mac)), [1, 29, 3, 1, 1]);
    assert_eq!(
        count_by_kind(&plan_for(&version, &mac_arm)),
        [1, 29, 3, 1, 1]
    );
    let plan = plan_for(&version, &windows);
    assert!(plan.files().iter().any(|file| file.destination.as_str()
        == "shared/libraries/tv/twitch/twitch-platform/5.16/twitch-platform-5.16-natives-windows-64.jar"));
}

#[tokio::test]
async fn plans_1_20_1_with_natives_as_classifier_libraries() {
    let version = resolve(&["1.20.1"]).await;
    let [windows, linux, ..] = systems();

    assert_eq!(
        count_by_kind(&plan_for(&version, &windows)),
        [1, 64, 0, 1, 1]
    );
    assert_eq!(count_by_kind(&plan_for(&version, &linux)), [1, 52, 0, 1, 1]);
}

#[tokio::test]
async fn plans_26_3() {
    let version = resolve(&["26.3"]).await;
    let [windows, ..] = systems();

    let plan = plan_for(&version, &windows);

    assert_eq!(count_by_kind(&plan), [1, 74, 0, 1, 1]);
    assert_eq!(
        plan.asset_index_file().unwrap().destination.as_str(),
        "shared/assets/indexes/34.json"
    );
}

#[tokio::test]
async fn plans_the_fabric_profile_with_checksum_files_for_unhashed_libraries() {
    let version = resolve(&["1.20.1", "fabric-loader-0.20.1-1.20.1"]).await;
    let [windows, ..] = systems();

    let plan = plan_for(&version, &windows);

    let unhashed: Vec<&str> = plan
        .files()
        .iter()
        .filter_map(|file| match &file.hash {
            ExpectedHash::MavenChecksum { url } => Some(url.as_str()),
            ExpectedHash::Published(_) | ExpectedHash::Sha512(_) => None,
        })
        .collect();
    assert_eq!(
        unhashed,
        [
            "https://maven.fabricmc.net/net/fabricmc/intermediary/1.20.1/intermediary-1.20.1.jar.sha1",
            "https://maven.fabricmc.net/net/fabricmc/fabric-loader/0.20.1/fabric-loader-0.20.1.jar.sha1",
        ]
    );
    assert_eq!(
        plan.files()[0].destination.as_str(),
        "shared/versions/1.20.1/1.20.1.jar"
    );
}

#[tokio::test]
async fn every_destination_is_unique_and_stays_under_the_shared_folder() {
    for ids in [
        &["1.7.10"][..],
        &["1.20.1"],
        &["26.3"],
        &["1.20.1", "fabric-loader-0.20.1-1.20.1"],
    ] {
        let version = resolve(ids).await;
        for system in systems() {
            let plan = plan_for(&version, &system);
            let mut seen = HashSet::new();
            for file in plan.files() {
                let destination = file.destination.as_str();
                assert!(destination.starts_with("shared/"), "{destination}");
                assert!(seen.insert(destination), "repeated {destination}");
            }
        }
    }
}

#[tokio::test]
async fn every_url_of_every_plan_is_https_on_an_allowed_host() {
    let allowed = AllowedHosts::official();
    for ids in [
        &["1.7.10"][..],
        &["1.20.1"],
        &["26.3"],
        &["1.20.1", "fabric-loader-0.20.1-1.20.1"],
    ] {
        let version = resolve(ids).await;
        for system in systems() {
            for file in plan_for(&version, &system).files() {
                let checksum = match &file.hash {
                    ExpectedHash::MavenChecksum { url } => Some(url),
                    ExpectedHash::Published(_) | ExpectedHash::Sha512(_) => None,
                };
                for url in std::iter::once(&file.url).chain(checksum) {
                    assert!(ensure_allowed_url(&allowed, url).is_ok(), "{url}");
                }
            }
        }
    }
}

#[tokio::test]
async fn the_1_7_10_client_comes_from_launcher_mojang_com() {
    let version = resolve(&["1.7.10"]).await;
    let [windows, ..] = systems();

    let plan = plan_for(&version, &windows);

    let client = &plan.files()[0];
    assert_eq!(client.kind, FileKind::Client);
    assert!(client.url.starts_with("https://launcher.mojang.com/"));
}
