//! Tests of the Fabric adapter against responses captured from the real service (see
//! `tests/fixtures/fabric/README.md`).

use launcher_app::testing::mod_loader_contract::{
    ModLoaderSubject, check_mod_loader_installer_contract,
};
use launcher_domain::loader::latest_stable_build;

use super::*;
use crate::testing::{FakeReply, FakeTransport};

const GAME_VERSIONS: &[u8] = include_bytes!("../../tests/fixtures/fabric/game-versions.json");
const BUILDS_FOR_1_20_1: &[u8] =
    include_bytes!("../../tests/fixtures/fabric/loaders-for-1.20.1.json");
const PROFILE_0_20_1_FOR_1_20_1: &[u8] =
    include_bytes!("../../tests/fixtures/versions/fabric-loader-0.20.1-1.20.1.json");

const GAME_URL: &str = "https://meta.fabricmc.net/v2/versions/game";
const BUILDS_URL: &str = "https://meta.fabricmc.net/v2/versions/loader/1.20.1";
const PROFILE_URL: &str = "https://meta.fabricmc.net/v2/versions/loader/1.20.1/0.20.1/profile/json";
const UNSUPPORTED_BUILDS_URL: &str = "https://meta.fabricmc.net/v2/versions/loader/1.7.10";
const UNSUPPORTED_PROFILE_URL: &str =
    "https://meta.fabricmc.net/v2/versions/loader/1.7.10/0.20.1/profile/json";
const UNKNOWN_BUILD_URL: &str =
    "https://meta.fabricmc.net/v2/versions/loader/1.20.1/0.0.0.404/profile/json";

fn id(raw: &str) -> VersionId {
    VersionId::parse(raw).unwrap()
}

fn build(raw: &str) -> LoaderVersion {
    LoaderVersion::parse(raw).unwrap()
}

/// The service as it answered when the fixtures were captured, including its way of saying
/// "not supported": `400` with `[]` for a list and with a short text for a profile.
fn service() -> FakeTransport {
    FakeTransport::new()
        .serve(GAME_URL, GAME_VERSIONS)
        .serve(BUILDS_URL, BUILDS_FOR_1_20_1)
        .serve(PROFILE_URL, PROFILE_0_20_1_FOR_1_20_1)
        .reply(UNSUPPORTED_BUILDS_URL, FakeReply::with_status(400, b"[]"))
        .reply(
            UNSUPPORTED_PROFILE_URL,
            FakeReply::with_status(400, b"no mappings version found for 1.7.10"),
        )
        .reply(
            UNKNOWN_BUILD_URL,
            FakeReply::with_status(400, b"no loader version found for 0.0.0.404"),
        )
}

fn fabric(transport: FakeTransport) -> FabricInstaller<FakeTransport> {
    FabricInstaller::with_transport(transport, AllowedHosts::official())
}

#[tokio::test]
async fn honours_the_mod_loader_contract() {
    check_mod_loader_installer_contract(ModLoaderSubject {
        loader: fabric(service()),
        supported: id("1.20.1"),
        unsupported: id("1.7.10"),
    })
    .await;
}

#[tokio::test]
async fn lists_the_game_versions_the_service_supports() {
    let versions = fabric(service()).game_versions().await.unwrap();

    assert_eq!(versions.len(), 10);
    assert_eq!(versions[0], id("26.4-pre-2"));
    assert!(versions.contains(&id("1.16.5")));
}

#[tokio::test]
async fn lists_builds_newest_first_and_the_first_stable_one_is_the_pick() {
    let builds = fabric(service()).builds(&id("1.20.1")).await.unwrap();

    assert_eq!(builds.len(), 4);
    assert_eq!(builds[0].version, build("0.20.1"));
    assert!(builds[0].is_stable);
    assert!(!builds[1].is_stable);
    assert_eq!(
        latest_stable_build(&builds).map(|b| b.version.clone()),
        Some(build("0.20.1"))
    );
}

#[tokio::test]
async fn returns_the_real_profile_inheriting_from_the_game_version() {
    let profile = fabric(service())
        .profile(&id("1.20.1"), &build("0.20.1"))
        .await
        .unwrap();

    assert_eq!(profile.id, id("fabric-loader-0.20.1-1.20.1"));
    assert_eq!(profile.inherits_from, Some(id("1.20.1")));
    assert_eq!(
        profile.main_class.as_deref(),
        Some("net.fabricmc.loader.impl.launch.knot.KnotClient")
    );
    assert_eq!(profile.libraries.len(), 8);
}

#[tokio::test]
async fn refuses_a_profile_that_is_not_the_one_asked_for() {
    // The right file, served for another build: the service must not be able to swap profiles.
    let transport = FakeTransport::new().serve(
        "https://meta.fabricmc.net/v2/versions/loader/1.20.1/0.19.5/profile/json",
        PROFILE_0_20_1_FOR_1_20_1,
    );

    let result = fabric(transport)
        .profile(&id("1.20.1"), &build("0.19.5"))
        .await;

    assert_eq!(result, Err(LoaderError::InvalidData));
}

#[tokio::test]
async fn refuses_a_profile_that_inherits_from_another_game_version() {
    let body = String::from_utf8_lossy(PROFILE_0_20_1_FOR_1_20_1)
        .replace(r#""inheritsFrom":"1.20.1""#, r#""inheritsFrom":"1.19.4""#);
    let transport = FakeTransport::new().serve(PROFILE_URL, body.as_bytes());

    let result = fabric(transport)
        .profile(&id("1.20.1"), &build("0.20.1"))
        .await;

    assert_eq!(result, Err(LoaderError::InvalidData));
}

#[tokio::test]
async fn refuses_answers_that_are_not_what_the_service_publishes() {
    let transport = FakeTransport::new()
        .serve(GAME_URL, b"<html>")
        .serve(BUILDS_URL, br#"{ "not": "a list" }"#)
        .serve(PROFILE_URL, b"{ not json");
    let fabric = fabric(transport);

    assert_eq!(fabric.game_versions().await, Err(LoaderError::InvalidData));
    assert_eq!(
        fabric.builds(&id("1.20.1")).await,
        Err(LoaderError::InvalidData)
    );
    assert_eq!(
        fabric.profile(&id("1.20.1"), &build("0.20.1")).await,
        Err(LoaderError::InvalidData)
    );
}

#[tokio::test]
async fn skips_a_build_that_cannot_name_a_profile() {
    let body = br#"[
        { "loader": { "version": "1.0-beta", "stable": false } },
        { "loader": { "version": "0.9.0", "stable": true } }
    ]"#;
    let transport = FakeTransport::new().serve(BUILDS_URL, body);

    let builds = fabric(transport).builds(&id("1.20.1")).await.unwrap();

    assert_eq!(
        builds,
        [LoaderBuild {
            version: build("0.9.0"),
            is_stable: true
        }]
    );
}

#[tokio::test]
async fn reports_an_unreachable_service_and_server_errors() {
    let down = fabric(FakeTransport::new().reply(GAME_URL, FakeReply::with_status(503, b"")));
    let offline = fabric(FakeTransport::new().reply(
        BUILDS_URL,
        FakeReply::Fail(crate::transport::TransportError::Unreachable),
    ));

    assert_eq!(down.game_versions().await, Err(LoaderError::Unreachable));
    assert_eq!(
        offline.builds(&id("1.20.1")).await,
        Err(LoaderError::Unreachable)
    );
}

#[tokio::test]
async fn never_requests_the_service_when_its_host_is_not_allowed() {
    let transport = service();
    let allowed = AllowedHosts::from_hosts(["libraries.minecraft.net"]);
    let fabric = FabricInstaller::with_transport(transport, allowed);

    let result = fabric.game_versions().await;

    assert_eq!(
        result,
        Err(LoaderError::HostNotAllowed {
            host: "meta.fabricmc.net".to_owned()
        })
    );
    assert_eq!(fabric.transport.requests(), Vec::<String>::new());
}

#[tokio::test]
async fn a_hostile_version_name_cannot_change_the_address() {
    let fabric = fabric(FakeTransport::new());

    for hostile in ["../../../evil", "a/b", "x?y=1", "x#frag", ".."] {
        let _ = fabric.builds(&id(hostile)).await;
    }

    for requested in fabric.transport.requests() {
        assert!(
            requested.starts_with("https://meta.fabricmc.net/v2/versions/loader/"),
            "{requested}"
        );
        let after = &requested["https://meta.fabricmc.net/v2/versions/loader/".len()..];
        assert!(!after.contains('/'), "{requested}");
        assert!(!after.contains('?') && !after.contains('#'), "{requested}");
    }
}
