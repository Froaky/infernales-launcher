use launcher_domain::loader::{LoaderBuild, LoaderKind, LoaderVersion};
use launcher_domain::version::details::VersionDetails;

use super::*;
use crate::testing::{InMemoryModLoader, InMemoryVersionSource};

fn id(raw: &str) -> VersionId {
    VersionId::parse(raw).unwrap()
}

fn fabric() -> InMemoryModLoader {
    InMemoryModLoader::new(
        LoaderKind::Fabric,
        vec![id("1.20.1")],
        vec![LoaderBuild {
            version: LoaderVersion::parse("0.20.1").unwrap(),
            is_stable: true,
        }],
    )
}

fn vanilla_1_20_1() -> VersionDetails {
    VersionDetails {
        id: id("1.20.1"),
        inherits_from: None,
        main_class: Some("net.minecraft.client.main.Main".to_owned()),
        java: None,
        client: None,
        client_owner: None,
        asset_index: None,
        logging: None,
        libraries: Vec::new(),
        arguments: None,
    }
}

fn profiles(loader: InMemoryModLoader) -> LoaderProfiles<InMemoryModLoader, InMemoryVersionSource> {
    LoaderProfiles::new(
        loader,
        InMemoryVersionSource::with_versions([vanilla_1_20_1()]),
    )
}

#[tokio::test]
async fn answers_a_loader_profile_from_the_loader_service() {
    let profile = profiles(fabric())
        .fetch(&id("fabric-loader-0.20.1-1.20.1"))
        .await
        .unwrap();

    assert_eq!(profile.id, id("fabric-loader-0.20.1-1.20.1"));
    assert_eq!(profile.inherits_from, Some(id("1.20.1")));
}

#[tokio::test]
async fn answers_every_other_version_from_the_wrapped_source() {
    let details = profiles(fabric()).fetch(&id("1.20.1")).await.unwrap();

    assert_eq!(details, vanilla_1_20_1());
}

#[tokio::test]
async fn does_not_ask_the_loader_for_plain_versions() {
    let failing = InMemoryModLoader::failing(LoaderKind::Fabric, LoaderError::Unreachable);

    let details = profiles(failing).fetch(&id("1.20.1")).await;

    assert!(details.is_ok());
}

#[tokio::test]
async fn reports_a_profile_the_loader_does_not_have_as_not_found() {
    let wanted = id("fabric-loader-0.1.0-1.20.1");

    let result = profiles(fabric()).fetch(&wanted).await;

    assert_eq!(result, Err(VersionSourceError::NotFound { id: wanted }));
}

#[tokio::test]
async fn maps_the_failures_of_the_loader_service() {
    let wanted = id("fabric-loader-0.20.1-1.20.1");
    let cases = [
        (LoaderError::Unreachable, VersionSourceError::Unreachable),
        (LoaderError::InvalidData, VersionSourceError::InvalidData),
        (
            LoaderError::HostNotAllowed {
                host: "evil.example".to_owned(),
            },
            VersionSourceError::HostNotAllowed {
                host: "evil.example".to_owned(),
            },
        ),
    ];
    for (failure, expected) in cases {
        let loader = InMemoryModLoader::failing(LoaderKind::Fabric, failure);

        let result = profiles(loader).fetch(&wanted).await;

        assert_eq!(result, Err(expected));
    }
}
