use super::*;

fn game(raw: &str) -> VersionId {
    VersionId::parse(raw).unwrap()
}

fn build(raw: &str) -> LoaderVersion {
    LoaderVersion::parse(raw).unwrap()
}

fn listed(raw: &str, is_stable: bool) -> LoaderBuild {
    LoaderBuild {
        version: build(raw),
        is_stable,
    }
}

#[test]
fn accepts_real_loader_builds() {
    for raw in ["0.20.1", "0.12.0", "0.14.0.5", "1.0+build.3", "a_b"] {
        assert!(LoaderVersion::parse(raw).is_ok(), "{raw}");
    }
}

#[test]
fn refuses_builds_that_could_leave_the_folder_or_break_the_profile_id() {
    for raw in [
        "", "..", ".1", "+1", "0.1-beta", "0 1", "a/b", "a\\b", "ñ", "é1",
    ] {
        assert_eq!(
            LoaderVersion::parse(raw),
            Err(InvalidLoaderVersion),
            "{raw:?}"
        );
    }
    let too_long = "1".repeat(LoaderVersion::MAX_LEN + 1);
    assert!(LoaderVersion::parse(&too_long).is_err());
    assert!(LoaderVersion::parse(&too_long[1..]).is_ok());
}

#[test]
fn names_the_fabric_profile_after_the_build_and_the_game_version() {
    let id = LoaderKind::Fabric.profile_id(&game("1.20.1"), &build("0.20.1"));

    assert_eq!(id, Some(game("fabric-loader-0.20.1-1.20.1")));
}

#[test]
fn vanilla_has_no_profile() {
    assert_eq!(
        LoaderKind::Vanilla.profile_id(&game("1.20.1"), &build("0.20.1")),
        None
    );
    assert_eq!(
        LoaderKind::Vanilla.parse_profile_id(&game("fabric-loader-0.20.1-1.20.1")),
        None
    );
}

#[test]
fn reads_a_profile_id_back_even_when_the_game_version_has_hyphens() {
    let id = LoaderKind::Fabric
        .profile_id(&game("26.4-pre-2"), &build("0.20.1"))
        .unwrap();

    let parsed = LoaderKind::Fabric.parse_profile_id(&id);

    assert_eq!(parsed, Some((build("0.20.1"), game("26.4-pre-2"))));
}

#[test]
fn does_not_take_other_versions_for_fabric_profiles() {
    for raw in [
        "1.20.1",
        "fabric-loader-0.20.1",
        "fabric-loader--1.20.1",
        "fabric-loader-../x-1.20.1",
        "fabric-loader-0.20.1-",
        "forge-47.2.0",
    ] {
        assert_eq!(
            LoaderKind::Fabric.parse_profile_id(&game(raw)),
            None,
            "{raw}"
        );
    }
}

#[test]
fn picks_the_first_stable_build_of_a_newest_first_list() {
    let builds = [
        listed("0.20.0", false),
        listed("0.19.5", true),
        listed("0.19.4", true),
    ];

    assert_eq!(
        latest_stable_build(&builds).unwrap().version,
        build("0.19.5")
    );
}

#[test]
fn has_no_build_to_pick_when_none_is_stable() {
    let builds = [listed("0.20.0", false)];

    assert_eq!(latest_stable_build(&builds), None);
    assert_eq!(latest_stable_build(&[]), None);
}

#[test]
fn plays_without_mods_whatever_is_available() {
    let version = game("1.20.1");

    assert_eq!(
        choose_loader(LoaderWish::NoMods, &version, &[]),
        Ok(LoaderKind::Vanilla)
    );
    assert_eq!(
        choose_loader(LoaderWish::NoMods, &version, &[LoaderKind::Fabric]),
        Ok(LoaderKind::Vanilla)
    );
}

#[test]
fn chooses_fabric_when_the_player_wants_mods_and_it_supports_the_version() {
    let chosen = choose_loader(LoaderWish::Mods, &game("1.20.1"), &[LoaderKind::Fabric]);

    assert_eq!(chosen, Ok(LoaderKind::Fabric));
}

#[test]
fn says_which_version_has_no_loader_when_the_player_wants_mods() {
    let chosen = choose_loader(LoaderWish::Mods, &game("1.7.10"), &[]);

    assert_eq!(
        chosen,
        Err(ChooseLoaderError::NoLoaderForVersion {
            game: game("1.7.10")
        })
    );
}

#[test]
fn never_chooses_vanilla_as_a_mod_loader() {
    let chosen = choose_loader(LoaderWish::Mods, &game("1.20.1"), &[LoaderKind::Vanilla]);

    assert!(chosen.is_err());
}

#[test]
fn gives_the_loader_the_player_named_when_it_supports_the_version() {
    let version = game("1.20.1");

    assert_eq!(
        choose_loader(
            LoaderWish::Specific(LoaderKind::Fabric),
            &version,
            &[LoaderKind::Fabric]
        ),
        Ok(LoaderKind::Fabric)
    );
    assert_eq!(
        choose_loader(LoaderWish::Specific(LoaderKind::Vanilla), &version, &[]),
        Ok(LoaderKind::Vanilla)
    );
}

#[test]
fn refuses_the_loader_the_player_named_when_it_does_not_support_the_version() {
    let version = game("1.7.10");

    assert_eq!(
        choose_loader(LoaderWish::Specific(LoaderKind::Fabric), &version, &[]),
        Err(ChooseLoaderError::NoLoaderForVersion { game: version })
    );
}

#[test]
fn names_each_kind_with_a_slug_that_reads_back() {
    for kind in [LoaderKind::Vanilla, LoaderKind::Fabric] {
        assert_eq!(LoaderKind::from_slug(kind.slug()), Some(kind));
    }
    assert_eq!(LoaderKind::Fabric.slug(), "fabric");
    assert_eq!(LoaderKind::from_slug("forge"), None);
}
