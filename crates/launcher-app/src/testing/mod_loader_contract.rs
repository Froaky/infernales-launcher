//! Contract of [`ModLoaderInstaller`]: what every implementation must answer, the real ones and
//! the fake alike.

use launcher_domain::loader::{LoaderKind, LoaderVersion};
use launcher_domain::version::VersionId;

use crate::ports::{LoaderError, ModLoaderInstaller};

/// What a contract run needs to know about the implementation under test.
pub struct ModLoaderSubject<L> {
    /// The implementation under test.
    pub loader: L,
    /// A Minecraft version it supports.
    pub supported: VersionId,
    /// A Minecraft version it does not support.
    pub unsupported: VersionId,
}

/// Runs every case of the [`ModLoaderInstaller`] contract.
///
/// # Panics
/// Panics, like any failing test, when the implementation breaks the contract.
pub async fn check_mod_loader_installer_contract<L: ModLoaderInstaller>(
    subject: ModLoaderSubject<L>,
) {
    let ModLoaderSubject {
        loader,
        supported,
        unsupported,
    } = subject;
    assert_ne!(
        loader.kind(),
        LoaderKind::Vanilla,
        "a loader is not vanilla"
    );

    lists_the_supported_versions(&loader, &supported, &unsupported).await;
    lists_builds_only_for_supported_versions(&loader, &supported, &unsupported).await;
    returns_the_profile_that_was_asked_for(&loader, &supported).await;
    refuses_a_profile_it_cannot_build(&loader, &supported, &unsupported).await;
}

async fn lists_the_supported_versions<L: ModLoaderInstaller>(
    loader: &L,
    supported: &VersionId,
    unsupported: &VersionId,
) {
    let versions = loader.game_versions().await;

    let Ok(versions) = versions else {
        unreachable!("the versions must be listed: {versions:?}")
    };
    assert!(versions.contains(supported), "{supported} must be listed");
    assert!(!versions.contains(unsupported), "{unsupported} must not be");
}

async fn lists_builds_only_for_supported_versions<L: ModLoaderInstaller>(
    loader: &L,
    supported: &VersionId,
    unsupported: &VersionId,
) {
    let builds = loader.builds(supported).await;
    let Ok(builds) = builds else {
        unreachable!("the builds must be listed: {builds:?}")
    };
    assert!(!builds.is_empty(), "a supported version has builds");
    assert!(
        builds.iter().any(|build| build.is_stable),
        "at least one build is stable"
    );

    assert_eq!(loader.builds(unsupported).await, Ok(Vec::new()));
}

async fn returns_the_profile_that_was_asked_for<L: ModLoaderInstaller>(
    loader: &L,
    supported: &VersionId,
) {
    let builds = loader.builds(supported).await.unwrap_or_default();
    let Some(build) = builds.first() else {
        unreachable!("checked before")
    };

    let profile = loader.profile(supported, &build.version).await;

    let Ok(profile) = profile else {
        unreachable!("the profile must be returned: {profile:?}")
    };
    assert_eq!(
        Some(profile.id),
        loader.kind().profile_id(supported, &build.version)
    );
    assert_eq!(profile.inherits_from.as_ref(), Some(supported));
    assert!(
        profile.main_class.is_some(),
        "a profile names its main class"
    );
    assert!(!profile.libraries.is_empty(), "a profile brings libraries");
}

async fn refuses_a_profile_it_cannot_build<L: ModLoaderInstaller>(
    loader: &L,
    supported: &VersionId,
    unsupported: &VersionId,
) {
    let builds = loader.builds(supported).await.unwrap_or_default();
    let Some(build) = builds.first() else {
        unreachable!("checked before")
    };
    let unknown = LoaderVersion::parse("0.0.0.404").unwrap_or_else(|_| unreachable!());

    for (game, version) in [(unsupported, &build.version), (supported, &unknown)] {
        let result = loader.profile(game, version).await;
        assert_eq!(
            result.map(|profile| profile.id),
            Err(LoaderError::Unsupported {
                game: game.clone(),
                build: version.clone()
            })
        );
    }
}
