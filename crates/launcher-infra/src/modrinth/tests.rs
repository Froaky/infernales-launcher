//! Tests of the Modrinth adapter against answers captured from the real service (see
//! `tests/fixtures/modrinth/README.md`).

use std::time::Duration;

use launcher_app::ports::ModSource;
use launcher_app::testing::mod_source_contract::{ModSourceSubject, check_mod_source_contract};
use launcher_app::testing::{FakeSleeper, ManualClock};
use launcher_domain::loader::LoaderKind;
use launcher_domain::mods::search::{ModSearch, SortOrder};
use launcher_domain::mods::{DependencyKind, ReleaseChannel, select_version};
use launcher_domain::version::VersionId;

use super::*;
use crate::testing::{FakeReply, FakeTransport};

const PROJECT_SODIUM: &[u8] = include_bytes!("../../tests/fixtures/modrinth/project-sodium.json");
const PROJECT_IRIS: &[u8] = include_bytes!("../../tests/fixtures/modrinth/project-iris.json");
const PROJECT_LITHIUM: &[u8] = include_bytes!("../../tests/fixtures/modrinth/project-lithium.json");
const PROJECT_FABRIC_API: &[u8] =
    include_bytes!("../../tests/fixtures/modrinth/project-fabric-api.json");
const PROJECT_FERRITE: &[u8] =
    include_bytes!("../../tests/fixtures/modrinth/project-ferrite-core.json");
const VERSIONS_SODIUM: &[u8] =
    include_bytes!("../../tests/fixtures/modrinth/versions-sodium-1.20.1.json");
const VERSIONS_IRIS: &[u8] =
    include_bytes!("../../tests/fixtures/modrinth/versions-iris-1.20.1.json");
const VERSIONS_LITHIUM: &[u8] =
    include_bytes!("../../tests/fixtures/modrinth/versions-lithium-1.20.1.json");
const VERSIONS_FABRIC_API: &[u8] =
    include_bytes!("../../tests/fixtures/modrinth/versions-fabric-api-1.20.1.json");
const VERSIONS_FERRITE: &[u8] =
    include_bytes!("../../tests/fixtures/modrinth/versions-ferrite-core-1.20.1.json");
const VERSIONS_OLD_MINECRAFT: &[u8] =
    include_bytes!("../../tests/fixtures/modrinth/versions-sodium-1.7.10.json");
const SEARCH_SODIUM: &[u8] =
    include_bytes!("../../tests/fixtures/modrinth/search-sodium-1.20.1.json");
const PROJECTS_CONTRACT: &[u8] =
    include_bytes!("../../tests/fixtures/modrinth/projects-contract.json");
const VERSIONS_CONTRACT: &[u8] =
    include_bytes!("../../tests/fixtures/modrinth/versions-contract.json");
const VERSIONS_PINNED_SODIUM: &[u8] =
    include_bytes!("../../tests/fixtures/modrinth/versions-pinned-sodium.json");

fn target(game: &str) -> ModTarget {
    ModTarget::new(VersionId::parse(game).unwrap(), LoaderKind::Fabric).unwrap()
}

fn id(raw: &str) -> ProjectId {
    ProjectId::parse(raw).unwrap()
}

fn address(segments: &[&str], query: &[(&str, String)]) -> String {
    url(segments, query).unwrap().to_string()
}

fn versions_address(slug: &str, game: &str) -> String {
    project_versions_url(slug, &target(game))
        .unwrap()
        .to_string()
}

/// The service as it answered when the fixtures were captured. Anything else is a `404`, as
/// it is for the real one.
fn service() -> FakeTransport {
    batches(projects_and_versions(FakeTransport::new()))
}

/// One project, and its versions for a Minecraft version, by id or by slug.
fn projects_and_versions(transport: FakeTransport) -> FakeTransport {
    transport
        .serve(&address(&["project", "sodium"], &[]), PROJECT_SODIUM)
        .serve(&address(&["project", "AANobbMI"], &[]), PROJECT_SODIUM)
        .serve(&address(&["project", "iris"], &[]), PROJECT_IRIS)
        .serve(&address(&["project", "lithium"], &[]), PROJECT_LITHIUM)
        .serve(
            &address(&["project", "fabric-api"], &[]),
            PROJECT_FABRIC_API,
        )
        .serve(&address(&["project", "ferrite-core"], &[]), PROJECT_FERRITE)
        .serve(&versions_address("sodium", "1.20.1"), VERSIONS_SODIUM)
        .serve(&versions_address("AANobbMI", "1.20.1"), VERSIONS_SODIUM)
        .serve(&versions_address("iris", "1.20.1"), VERSIONS_IRIS)
        .serve(&versions_address("lithium", "1.20.1"), VERSIONS_LITHIUM)
        .serve(
            &versions_address("fabric-api", "1.20.1"),
            VERSIONS_FABRIC_API,
        )
        .serve(
            &versions_address("ferrite-core", "1.20.1"),
            VERSIONS_FERRITE,
        )
        .serve(
            &versions_address("sodium", "1.7.10"),
            VERSIONS_OLD_MINECRAFT,
        )
}

/// Searching, and the requests that name several projects or versions.
fn batches(transport: FakeTransport) -> FakeTransport {
    let search = ModSearch::new("sodium", target("1.20.1"), SortOrder::Relevance).page(0, 5);
    let ids = |list: &[&str]| json_list(list.iter().copied());
    transport
        .serve(search_url(&search).unwrap().as_ref(), SEARCH_SODIUM)
        .serve(
            &address(
                &["projects"],
                &[("ids", ids(&["no-such-mod-xyz", "sodium"]))],
            ),
            PROJECTS_CONTRACT,
        )
        .serve(
            &address(&["versions"], &[("ids", ids(&["zzzzzzzz", "OihdIimA"]))]),
            VERSIONS_CONTRACT,
        )
        .serve(
            &address(&["versions"], &[("ids", ids(&["ryOMVRuG"]))]),
            VERSIONS_PINNED_SODIUM,
        )
}

type Source = ModrinthSource<FakeTransport, FakeSleeper, ManualClock>;

fn modrinth(transport: FakeTransport) -> Source {
    ModrinthSource::with_parts(
        transport,
        AllowedHosts::official(),
        FakeSleeper::new(),
        ManualClock::new(),
    )
}

#[tokio::test]
async fn honours_the_mod_source_contract() {
    check_mod_source_contract(ModSourceSubject {
        source: modrinth(service()),
        known: id("sodium"),
        known_search: "sodium".to_owned(),
        unknown: id("no-such-mod-xyz"),
        unknown_version: ModVersionId::parse("zzzzzzzz").unwrap(),
        target: target("1.20.1"),
        unsupported: target("1.7.10"),
    })
    .await;
}

#[tokio::test]
async fn reads_a_project_with_its_real_fields() {
    let sodium = modrinth(service()).project(&id("sodium")).await.unwrap();

    assert_eq!(sodium.id, id("AANobbMI"));
    assert_eq!(sodium.title, "Sodium");
    assert_eq!(sodium.client_side, launcher_domain::mods::Side::Required);
    assert_eq!(sodium.server_side, launcher_domain::mods::Side::Unsupported);
    assert!(sodium.categories.contains(&"optimization".to_owned()));
    assert!(
        sodium
            .icon_url
            .as_deref()
            .unwrap()
            .starts_with("https://cdn.modrinth.com/")
    );
    assert!(sodium.downloads > 1_000_000);
}

#[tokio::test]
async fn reads_a_search_page_with_the_total() {
    let search = ModSearch::new("sodium", target("1.20.1"), SortOrder::Relevance).page(0, 5);

    let page = modrinth(service()).search(&search).await.unwrap();

    assert_eq!(page.hits.len(), 5);
    assert_eq!(page.total, 42);
    assert_eq!(page.hits[0].slug, "sodium");
    assert_eq!(page.hits[0].id, id("AANobbMI"));
}

#[tokio::test]
async fn reads_the_files_with_the_hash_and_size_to_verify() {
    let versions = modrinth(service())
        .project_versions(&id("iris"), &target("1.20.1"))
        .await
        .unwrap();
    let newest = versions
        .iter()
        .find(|v| v.number == "1.7.6+1.20.1")
        .unwrap();

    let file = newest.installable_file().unwrap();

    assert_eq!(file.file_name, "iris-1.7.6+mc1.20.1.jar");
    assert_eq!(file.size, 2_726_899);
    assert_eq!(
        file.sha512.to_string(),
        "f1337b0441c31269bd3bfcb28647d521326a83e73128c1ac8d065615f8a5a4ca1e8c96a468b356584236ece5b164ec8d8a52b1878064f4e391ecf4f32885e301"
    );
    assert_eq!(
        file.url,
        "https://cdn.modrinth.com/data/YL57xq9U/versions/s5eFLITc/iris-1.7.6%2Bmc1.20.1.jar"
    );
    assert!(file.is_primary);
}

#[tokio::test]
async fn iris_requires_sodium_and_pins_the_version_the_author_tested() {
    let source = modrinth(service());
    let versions = source
        .project_versions(&id("iris"), &target("1.20.1"))
        .await
        .unwrap();
    let newest = versions
        .iter()
        .find(|v| v.number == "1.7.6+1.20.1")
        .unwrap();

    let required: Vec<_> = newest.required_dependencies().collect();

    assert_eq!(required.len(), 1);
    assert_eq!(required[0].project, Some(id("AANobbMI")));
    assert_eq!(
        required[0].version,
        Some(ModVersionId::parse("ryOMVRuG").unwrap())
    );
    assert_eq!(required[0].kind, DependencyKind::Required);
    let pinned = source
        .versions(&[ModVersionId::parse("ryOMVRuG").unwrap()])
        .await
        .unwrap();
    assert_eq!(pinned[0].number, "mc1.20.1-0.5.12-beta.2-fabric");
    assert_eq!(pinned[0].channel, ReleaseChannel::Beta);
}

#[tokio::test]
async fn picks_the_newest_release_for_each_real_mod() {
    let source = modrinth(service());
    let target = target("1.20.1");
    let expected = [
        ("sodium", "mc1.20.1-0.5.13-fabric"),
        ("lithium", "mc1.20.1-0.11.4-fabric"),
        ("fabric-api", "0.92.12+1.20.1"),
        ("ferrite-core", "6.0.1"),
        ("iris", "1.7.6+1.20.1"),
    ];

    for (slug, number) in expected {
        let versions = source.project_versions(&id(slug), &target).await.unwrap();
        let best = select_version(&versions, &target).unwrap();
        assert_eq!(best.number, number, "{slug}");
        assert!(best.loaders.contains(&LoaderKind::Fabric));
        assert!(best.installable_file().is_some(), "{slug}");
    }
}

#[tokio::test]
async fn an_unsupported_game_version_has_no_versions() {
    let versions = modrinth(service())
        .project_versions(&id("sodium"), &target("1.7.10"))
        .await;

    assert_eq!(versions, Ok(Vec::new()));
}

fn version_json(extra_file: &str, dependency: &str) -> Vec<u8> {
    format!(
        r#"[{{"id":"abcd1234","project_id":"proj1234","version_number":"1.0","version_type":"release",
        "game_versions":["1.20.1"],"loaders":["fabric","forge"],"date_published":"2026-01-01T00:00:00Z",
        "files":[{{"hashes":{{"sha1":"a"}},"url":"https://cdn.modrinth.com/a.jar","filename":"nohash.jar","primary":true,"size":5}}{extra_file}],
        "dependencies":[{dependency}]}}]"#
    )
    .into_bytes()
}

fn source_answering(body: &[u8]) -> Source {
    let address = versions_address("proj1234", "1.20.1");
    modrinth(FakeTransport::new().serve(&address, body))
}

#[tokio::test]
async fn leaves_out_a_file_that_cannot_be_verified() {
    let good = format!(
        r#",{{"hashes":{{"sha512":"{}"}},"url":"https://cdn.modrinth.com/b.jar","filename":"good.jar","primary":false,"size":7}}"#,
        "ab".repeat(64)
    );
    let source = source_answering(&version_json(&good, ""));

    let versions = source
        .project_versions(&id("proj1234"), &target("1.20.1"))
        .await
        .unwrap();

    assert_eq!(versions[0].files.len(), 1);
    assert_eq!(
        versions[0].installable_file().unwrap().file_name,
        "good.jar"
    );
    assert_eq!(versions[0].loaders, [LoaderKind::Fabric]);
}

#[tokio::test]
async fn a_version_with_no_verifiable_file_cannot_be_installed() {
    let source = source_answering(&version_json("", ""));

    let versions = source
        .project_versions(&id("proj1234"), &target("1.20.1"))
        .await
        .unwrap();

    assert!(versions[0].installable_file().is_none());
}

#[tokio::test]
async fn drops_dependencies_it_does_not_understand() {
    let dependencies = r#"{"project_id":"dep12345","version_id":null,"dependency_type":"required"},
        {"project_id":"dep22222","version_id":null,"dependency_type":"mystery"},
        {"project_id":"bad/id","version_id":null,"dependency_type":"required"},
        {"project_id":null,"version_id":null,"dependency_type":"required"},
        {"project_id":"dep33333","version_id":"ver12345","dependency_type":"incompatible"}"#;
    let source = source_answering(&version_json("", dependencies));

    let versions = source
        .project_versions(&id("proj1234"), &target("1.20.1"))
        .await
        .unwrap();

    let kinds: Vec<_> = versions[0].dependencies.iter().map(|d| d.kind).collect();
    assert_eq!(
        kinds,
        [DependencyKind::Required, DependencyKind::Incompatible]
    );
}

#[tokio::test]
async fn a_version_of_another_game_version_is_not_trusted_even_if_the_server_sent_it() {
    let wrong = String::from_utf8(version_json("", "")).unwrap().replace(
        r#""game_versions":["1.20.1"]"#,
        r#""game_versions":["1.19.4"]"#,
    );
    let source = source_answering(wrong.as_bytes());

    let versions = source
        .project_versions(&id("proj1234"), &target("1.20.1"))
        .await;

    assert_eq!(versions, Ok(Vec::new()));
}

#[tokio::test]
async fn nonsense_from_the_server_is_invalid_data_not_a_panic() {
    let source = source_answering(b"<html>maintenance</html>");

    let result = source
        .project_versions(&id("proj1234"), &target("1.20.1"))
        .await;

    assert_eq!(result, Err(ModSourceError::InvalidData));
}

#[tokio::test]
async fn texts_from_the_server_are_cut_to_a_sane_length() {
    let long = "x".repeat(5_000);
    let body = format!(
        r#"{{"id":"abcd1234","slug":"a","title":"{long}","description":"{long}","icon_url":null,"downloads":1,"categories":[],"client_side":"weird","server_side":null}}"#
    );
    let address = address(&["project", "a"], &[]);
    let source = modrinth(FakeTransport::new().serve(&address, body.as_bytes()));

    let project = source.project(&id("a")).await.unwrap();

    assert_eq!(project.title.chars().count(), 120);
    assert_eq!(project.description.chars().count(), 400);
    assert_eq!(project.client_side, launcher_domain::mods::Side::Unknown);
}

#[tokio::test]
async fn waits_as_long_as_modrinth_asks_and_tries_again() {
    let address = address(&["project", "sodium"], &[]);
    let transport = FakeTransport::new()
        .reply(&address, FakeReply::rate_limited(7))
        .reply(&address, FakeReply::ok(PROJECT_SODIUM));
    let source = modrinth(transport);

    let project = source.project(&id("sodium")).await.unwrap();

    assert_eq!(project.slug, "sodium");
    assert_eq!(source.sleeper.waits(), [Duration::from_secs(7)]);
    assert_eq!(source.transport.requests().len(), 2);
}

#[tokio::test]
async fn does_not_wait_longer_than_the_limit_and_says_when_to_try_again() {
    let address = address(&["project", "sodium"], &[]);
    let source = modrinth(FakeTransport::new().reply(&address, FakeReply::rate_limited(60)));

    let result = source.project(&id("sodium")).await;

    assert_eq!(
        result,
        Err(ModSourceError::RateLimited {
            retry_after: Some(Duration::from_secs(60))
        })
    );
    assert_eq!(source.sleeper.waits(), Vec::<Duration>::new());
    assert_eq!(source.transport.requests().len(), 1);
}

#[tokio::test]
async fn gives_up_after_a_few_rate_limited_retries() {
    let address = address(&["project", "sodium"], &[]);
    let source = modrinth(FakeTransport::new().reply(&address, FakeReply::rate_limited(1)));

    let result = source.project(&id("sodium")).await;

    assert!(matches!(result, Err(ModSourceError::RateLimited { .. })));
    assert_eq!(source.sleeper.waits().len(), 2);
    assert_eq!(source.transport.requests().len(), 3);
}

#[tokio::test]
async fn a_server_error_is_unreachable() {
    let address = address(&["project", "sodium"], &[]);
    let source = modrinth(FakeTransport::new().reply(&address, FakeReply::with_status(503, b"")));

    assert_eq!(
        source.project(&id("sodium")).await,
        Err(ModSourceError::Unreachable)
    );
}

#[tokio::test]
async fn keeps_an_answer_for_a_minute_and_asks_again_after_that() {
    let source = modrinth(service());
    let search = ModSearch::new("sodium", target("1.20.1"), SortOrder::Relevance).page(0, 5);

    source.search(&search).await.unwrap();
    source.search(&search).await.unwrap();
    assert_eq!(source.transport.requests().len(), 1);

    source.clock.advance(Duration::from_secs(61));
    source.search(&search).await.unwrap();
    assert_eq!(source.transport.requests().len(), 2);
}

#[tokio::test]
async fn a_host_that_is_not_allowed_is_never_requested() {
    let source = ModrinthSource::with_parts(
        service(),
        AllowedHosts::from_hosts(["cdn.modrinth.com"]),
        FakeSleeper::new(),
        ManualClock::new(),
    );

    let result = source.project(&id("sodium")).await;

    assert_eq!(
        result,
        Err(ModSourceError::HostNotAllowed {
            host: "api.modrinth.com".to_owned()
        })
    );
    assert_eq!(source.transport.requests(), Vec::<String>::new());
}

#[tokio::test]
async fn a_batch_larger_than_the_limit_is_split_into_requests() {
    let ids: Vec<ProjectId> = (0..120).map(|n| id(&format!("mod{n}"))).collect();
    let names: Vec<String> = ids.iter().map(ToString::to_string).collect();
    let transport = names
        .chunks(50)
        .fold(FakeTransport::new(), |transport, chunk| {
            let list = json_list(chunk.iter().map(String::as_str));
            transport.serve(&address(&["projects"], &[("ids", list)]), b"[]")
        });
    let source = modrinth(transport);

    let found = source.projects(&ids).await;

    assert_eq!(found, Ok(Vec::new()));
    assert_eq!(source.transport.requests().len(), 3);
}
