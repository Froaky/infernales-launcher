use launcher_domain::loader::{LoaderBuild, LoaderVersion};

use super::*;
use crate::testing::InMemoryModLoader;

fn id(raw: &str) -> VersionId {
    VersionId::parse(raw).unwrap()
}

fn build(raw: &str, is_stable: bool) -> LoaderBuild {
    LoaderBuild {
        version: LoaderVersion::parse(raw).unwrap(),
        is_stable,
    }
}

fn fabric(builds: Vec<LoaderBuild>) -> InMemoryModLoader {
    InMemoryModLoader::new(LoaderKind::Fabric, vec![id("1.20.1")], builds)
}

fn fabric_with(version: &str) -> Loader {
    Loader::Fabric {
        loader_version: LoaderVersion::parse(version).unwrap(),
    }
}

#[tokio::test]
async fn picks_the_newest_stable_build_when_the_player_wants_mods() {
    let loader = fabric(vec![
        build("0.21.0", false),
        build("0.20.1", true),
        build("0.19.0", true),
    ]);

    let resolved = ResolveLoader::new(loader)
        .execute(&id("1.20.1"), LoaderWish::Mods)
        .await;

    assert_eq!(resolved, Ok(fabric_with("0.20.1")));
}

#[tokio::test]
async fn picks_fabric_when_the_player_names_it() {
    let loader = fabric(vec![build("0.20.1", true)]);

    let resolved = ResolveLoader::new(loader)
        .execute(&id("1.20.1"), LoaderWish::Specific(LoaderKind::Fabric))
        .await;

    assert_eq!(resolved, Ok(fabric_with("0.20.1")));
}

#[tokio::test]
async fn plays_without_mods_without_asking_the_service() {
    let down = InMemoryModLoader::failing(LoaderKind::Fabric, LoaderError::Unreachable);

    let resolved = ResolveLoader::new(down)
        .execute(&id("1.20.1"), LoaderWish::NoMods)
        .await;

    assert_eq!(resolved, Ok(Loader::Vanilla));
}

#[tokio::test]
async fn says_so_when_the_version_has_no_loader() {
    let loader = fabric(vec![build("0.20.1", true)]);

    let resolved = ResolveLoader::new(loader)
        .execute(&id("1.7.10"), LoaderWish::Mods)
        .await;

    assert_eq!(
        resolved,
        Err(ResolveLoaderError::Choice(
            ChooseLoaderError::NoLoaderForVersion { game: id("1.7.10") }
        ))
    );
}

#[tokio::test]
async fn says_so_when_the_loader_has_no_stable_build() {
    let loader = fabric(vec![build("0.21.0", false)]);

    let resolved = ResolveLoader::new(loader)
        .execute(&id("1.20.1"), LoaderWish::Mods)
        .await;

    assert_eq!(
        resolved,
        Err(ResolveLoaderError::NoStableBuild { game: id("1.20.1") })
    );
}

#[tokio::test]
async fn passes_on_the_failure_of_the_service() {
    let down = InMemoryModLoader::failing(LoaderKind::Fabric, LoaderError::Unreachable);

    let resolved = ResolveLoader::new(down)
        .execute(&id("1.20.1"), LoaderWish::Mods)
        .await;

    assert_eq!(
        resolved,
        Err(ResolveLoaderError::Service(LoaderError::Unreachable))
    );
}

#[tokio::test]
async fn lists_the_loader_with_its_newest_stable_build() {
    let loader = fabric(vec![build("0.21.0", false), build("0.20.1", true)]);

    let options = ResolveLoader::new(loader).options(&id("1.20.1")).await;

    assert_eq!(
        options,
        Ok(vec![LoaderOption {
            kind: LoaderKind::Fabric,
            recommended: LoaderVersion::parse("0.20.1").unwrap(),
        }])
    );
}

#[tokio::test]
async fn lists_nothing_for_a_version_no_loader_supports() {
    let loader = fabric(vec![build("0.20.1", true)]);

    let options = ResolveLoader::new(loader).options(&id("1.7.10")).await;

    assert_eq!(options, Ok(vec![]));
}

#[tokio::test]
async fn lists_nothing_when_the_loader_has_no_stable_build() {
    let loader = fabric(vec![build("0.21.0", false)]);

    let options = ResolveLoader::new(loader).options(&id("1.20.1")).await;

    assert_eq!(options, Ok(vec![]));
}
