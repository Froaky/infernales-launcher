//! Tests of the dependency resolution. `drive` plays the part of the use case, answering every
//! need from an in-memory catalogue, one chosen mod at a time on a copy of the state.

use std::collections::HashMap;

use super::*;
use crate::integrity::Sha512Hex;
use crate::loader::LoaderKind;
use crate::mods::file_name::ModFileName;
use crate::mods::installed::InstalledMod;
use crate::mods::project::{Dependency, DependencyKind, ReleaseChannel, Side};
use crate::version::VersionId;

fn id(raw: &str) -> ProjectId {
    ProjectId::parse(raw).unwrap()
}

fn target() -> ModTarget {
    ModTarget::new(VersionId::parse("1.20.1").unwrap(), LoaderKind::Fabric).unwrap()
}

fn project(slug: &str) -> ModProject {
    ModProject {
        id: id(slug),
        slug: slug.to_owned(),
        title: slug.to_uppercase(),
        description: String::new(),
        icon_url: None,
        downloads: 0,
        categories: Vec::new(),
        client_side: Side::Unknown,
        server_side: Side::Unknown,
    }
}

fn dependency(slug: &str, kind: DependencyKind) -> Dependency {
    Dependency {
        project: Some(id(slug)),
        version: None,
        kind,
    }
}

fn version_of(slug: &str, number: &str, size: u64, dependencies: Vec<Dependency>) -> ModVersion {
    ModVersion {
        id: ModVersionId::parse(&format!("{slug}-{number}")).unwrap(),
        project: id(slug),
        number: number.to_owned(),
        channel: ReleaseChannel::Release,
        game_versions: vec![VersionId::parse("1.20.1").unwrap()],
        loaders: vec![LoaderKind::Fabric],
        files: vec![ModFile {
            url: format!("https://cdn.modrinth.com/data/{slug}/{number}.jar"),
            file_name: format!("{slug}-{number}.jar"),
            sha512: Sha512Hex::from_bytes([3; 64]),
            size,
            is_primary: true,
        }],
        dependencies,
        published: format!("2026-01-{number:0>2}"),
    }
}

fn simple(slug: &str, dependencies: Vec<Dependency>) -> ModVersion {
    version_of(slug, "1", 1_000, dependencies)
}

/// What the "source" knows: every project with all its versions.
#[derive(Default)]
struct Catalogue(HashMap<ProjectId, (ModProject, Vec<ModVersion>)>);

impl Catalogue {
    fn with(mut self, slug: &str, versions: Vec<ModVersion>) -> Self {
        self.0.insert(id(slug), (project(slug), versions));
        self
    }

    fn versions(&self, slug: &str) -> &[ModVersion] {
        &self.0[&id(slug)].1
    }
}

/// Resolves the chosen mods in order, the way the use case does.
fn drive(catalogue: &Catalogue, installed: InstalledMods, chosen: &[&str]) -> ModInstallPlan {
    let mut resolution = Resolution::new(target(), installed);
    for slug in chosen {
        let mut trial = resolution.clone();
        match resolve_one(catalogue, &mut trial, slug) {
            Ok(()) => resolution = trial,
            Err(reason) => resolution.skip(id(slug), Some(slug.to_uppercase()), reason),
        }
    }
    resolution.into_plan()
}

fn resolve_one(
    catalogue: &Catalogue,
    resolution: &mut Resolution,
    slug: &str,
) -> Result<(), SkipReason> {
    let (found, versions) = &catalogue.0[&id(slug)];
    let best = select_version(versions, &target()).ok_or(SkipReason::NoCompatibleVersion)?;
    resolution.add_root(found.clone(), best.clone(), InstallReason::Chosen)?;
    while let Some(need) = resolution.next_need() {
        let name = need.project.clone().unwrap();
        let (found, versions) = catalogue
            .0
            .get(&name)
            .cloned()
            .unwrap_or_else(|| (project(name.as_str()), Vec::new()));
        resolution.supply(&need, found, &versions)?;
    }
    Ok(())
}

fn names(plan: &ModInstallPlan) -> Vec<String> {
    plan.entries
        .iter()
        .map(|entry| entry.project.slug.clone())
        .collect()
}

fn installed_mod(slug: &str, version: &str, reason: InstallReason) -> InstalledMod {
    InstalledMod {
        project: id(slug),
        slug: slug.to_owned(),
        title: slug.to_uppercase(),
        version: ModVersionId::parse(version).unwrap(),
        version_number: "0".to_owned(),
        file_name: ModFileName::sanitize(&format!("{slug}.jar")).unwrap(),
        sha512: Sha512Hex::from_bytes([3; 64]),
        size: 1,
        reason,
        requires: Vec::new(),
        incompatible: Vec::new(),
    }
}

#[test]
fn a_mod_without_dependencies_is_one_entry_chosen_by_the_player() {
    let catalogue = Catalogue::default().with("lithium", vec![simple("lithium", vec![])]);

    let plan = drive(&catalogue, InstalledMods::default(), &["lithium"]);

    assert_eq!(names(&plan), ["lithium"]);
    assert_eq!(plan.entries[0].reason, InstallReason::Chosen);
    assert_eq!(plan.entries[0].action, PlanAction::Install);
    assert_eq!(plan.entries[0].required_by.len(), 0);
    assert_eq!(plan.download_bytes(), 1_000);
}

#[test]
fn a_required_dependency_is_installed_and_says_who_dragged_it_in() {
    let catalogue = Catalogue::default()
        .with("sodium", vec![simple("sodium", vec![])])
        .with(
            "iris",
            vec![simple(
                "iris",
                vec![dependency("sodium", DependencyKind::Required)],
            )],
        );

    let plan = drive(&catalogue, InstalledMods::default(), &["iris"]);

    assert_eq!(names(&plan), ["iris", "sodium"]);
    assert_eq!(plan.entries[1].reason, InstallReason::Dependency);
    assert_eq!(plan.entries[1].required_by, [id("iris")]);
    assert_eq!(plan.download_bytes(), 2_000);
}

#[test]
fn optional_embedded_and_unknown_kinds_of_dependency_install_nothing() {
    let catalogue = Catalogue::default().with(
        "a",
        vec![simple(
            "a",
            vec![
                dependency("b", DependencyKind::Optional),
                dependency("c", DependencyKind::Embedded),
            ],
        )],
    );

    let plan = drive(&catalogue, InstalledMods::default(), &["a"]);

    assert_eq!(names(&plan), ["a"]);
}

#[test]
fn a_dependency_that_is_already_installed_is_not_downloaded_again() {
    let catalogue = Catalogue::default()
        .with("sodium", vec![simple("sodium", vec![])])
        .with(
            "iris",
            vec![simple(
                "iris",
                vec![dependency("sodium", DependencyKind::Required)],
            )],
        );
    let installed = InstalledMods::new(vec![installed_mod("sodium", "old", InstallReason::Chosen)]);

    let plan = drive(&catalogue, installed, &["iris"]);

    assert_eq!(names(&plan), ["iris"]);
}

#[test]
fn a_dependency_shared_by_two_chosen_mods_appears_once_and_lists_both() {
    let needs_core = |slug| simple(slug, vec![dependency("core", DependencyKind::Required)]);
    let catalogue = Catalogue::default()
        .with("core", vec![simple("core", vec![])])
        .with("a", vec![needs_core("a")])
        .with("b", vec![needs_core("b")]);

    let plan = drive(&catalogue, InstalledMods::default(), &["a", "b"]);

    assert_eq!(names(&plan), ["a", "core", "b"]);
    assert_eq!(plan.entries[1].required_by, [id("a"), id("b")]);
}

#[test]
fn choosing_a_mod_that_was_only_a_dependency_makes_it_chosen() {
    let catalogue = Catalogue::default()
        .with("sodium", vec![simple("sodium", vec![])])
        .with(
            "iris",
            vec![simple(
                "iris",
                vec![dependency("sodium", DependencyKind::Required)],
            )],
        );

    let plan = drive(&catalogue, InstalledMods::default(), &["iris", "sodium"]);

    assert_eq!(names(&plan), ["iris", "sodium"]);
    assert_eq!(plan.entries[1].reason, InstallReason::Chosen);
    assert_eq!(plan.entries[1].required_by, [id("iris")]);
}

#[test]
fn a_cycle_of_dependencies_ends_with_each_mod_once() {
    let catalogue = Catalogue::default()
        .with(
            "a",
            vec![simple("a", vec![dependency("b", DependencyKind::Required)])],
        )
        .with(
            "b",
            vec![simple("b", vec![dependency("a", DependencyKind::Required)])],
        );

    let plan = drive(&catalogue, InstalledMods::default(), &["a"]);

    assert_eq!(names(&plan), ["a", "b"]);
    assert_eq!(plan.entries[0].reason, InstallReason::Chosen);
}

#[test]
fn a_chain_longer_than_the_limit_is_skipped_with_nothing_left_behind() {
    let mut catalogue = Catalogue::default();
    let length = MAX_DEPENDENCY_DEPTH + 2;
    for position in 0..length {
        let deps = if position + 1 < length {
            vec![dependency(
                &format!("m{}", position + 1),
                DependencyKind::Required,
            )]
        } else {
            vec![]
        };
        let slug = format!("m{position}");
        catalogue = catalogue.with(&slug, vec![simple(&slug, deps)]);
    }

    let plan = drive(&catalogue, InstalledMods::default(), &["m0"]);

    assert_eq!(plan.entries.len(), 0);
    assert_eq!(plan.skipped[0].reason, SkipReason::LimitExceeded);
}

#[test]
fn a_chain_exactly_at_the_limit_is_installed() {
    let mut catalogue = Catalogue::default();
    let length = MAX_DEPENDENCY_DEPTH + 1;
    for position in 0..length {
        let deps = if position + 1 < length {
            vec![dependency(
                &format!("m{}", position + 1),
                DependencyKind::Required,
            )]
        } else {
            vec![]
        };
        let slug = format!("m{position}");
        catalogue = catalogue.with(&slug, vec![simple(&slug, deps)]);
    }

    let plan = drive(&catalogue, InstalledMods::default(), &["m0"]);

    assert_eq!(plan.entries.len(), length);
}

#[test]
fn a_plan_with_too_many_mods_skips_the_ones_that_do_not_fit() {
    let mut catalogue = Catalogue::default();
    let slugs: Vec<String> = (0..MAX_PLAN_MODS + 2).map(|n| format!("mod{n}")).collect();
    for slug in &slugs {
        catalogue = catalogue.with(slug, vec![simple(slug, vec![])]);
    }
    let chosen: Vec<&str> = slugs.iter().map(String::as_str).collect();

    let plan = drive(&catalogue, InstalledMods::default(), &chosen);

    assert_eq!(plan.entries.len(), MAX_PLAN_MODS);
    assert_eq!(plan.skipped.len(), 2);
    assert!(
        plan.skipped
            .iter()
            .all(|skip| skip.reason == SkipReason::LimitExceeded)
    );
}

#[test]
fn a_file_over_the_size_limit_is_refused() {
    let big = version_of("big", "1", MAX_FILE_BYTES + 1, vec![]);
    let catalogue = Catalogue::default().with("big", vec![big]);

    let plan = drive(&catalogue, InstalledMods::default(), &["big"]);

    assert_eq!(plan.skipped[0].reason, SkipReason::TooLarge);
}

#[test]
fn a_plan_that_would_download_too_much_skips_the_last_mod() {
    let slugs = ["a", "b", "c", "d", "e"];
    let mut catalogue = Catalogue::default();
    for slug in slugs {
        catalogue = catalogue.with(slug, vec![version_of(slug, "1", MAX_FILE_BYTES, vec![])]);
    }

    let plan = drive(&catalogue, InstalledMods::default(), &slugs);

    assert_eq!(names(&plan), ["a", "b", "c", "d"]);
    assert_eq!(plan.download_bytes(), MAX_PLAN_BYTES);
    assert_eq!(plan.skipped[0].reason, SkipReason::TooLarge);
}

#[test]
fn a_mod_with_no_version_for_the_instance_is_skipped() {
    let mut other_game = simple("old", vec![]);
    other_game.game_versions = vec![VersionId::parse("1.12.2").unwrap()];
    let catalogue = Catalogue::default().with("old", vec![other_game]);

    let plan = drive(&catalogue, InstalledMods::default(), &["old"]);

    assert_eq!(plan.entries.len(), 0);
    assert_eq!(plan.skipped[0].reason, SkipReason::NoCompatibleVersion);
    assert_eq!(plan.skipped[0].project, id("old"));
}

#[test]
fn a_missing_required_dependency_skips_the_mod_and_drops_what_it_had_added() {
    let catalogue = Catalogue::default()
        .with("helper", vec![simple("helper", vec![])])
        .with(
            "app",
            vec![simple(
                "app",
                vec![
                    dependency("helper", DependencyKind::Required),
                    dependency("ghost", DependencyKind::Required),
                ],
            )],
        )
        .with("fine", vec![simple("fine", vec![])]);

    let plan = drive(&catalogue, InstalledMods::default(), &["app", "fine"]);

    assert_eq!(names(&plan), ["fine"]);
    assert_eq!(
        plan.skipped[0].reason,
        SkipReason::MissingDependency {
            dependency: "GHOST".to_owned()
        }
    );
}

#[test]
fn a_mod_incompatible_with_one_in_the_plan_is_reported_not_installed() {
    let catalogue = Catalogue::default()
        .with("optifine", vec![simple("optifine", vec![])])
        .with(
            "sodium",
            vec![simple(
                "sodium",
                vec![dependency("optifine", DependencyKind::Incompatible)],
            )],
        );

    let plan = drive(
        &catalogue,
        InstalledMods::default(),
        &["optifine", "sodium"],
    );

    assert_eq!(names(&plan), ["optifine"]);
    assert_eq!(
        plan.skipped[0].reason,
        SkipReason::Conflict {
            with: "OPTIFINE".to_owned()
        }
    );
}

#[test]
fn the_conflict_is_found_whichever_of_the_two_mods_declares_it() {
    let catalogue = Catalogue::default()
        .with(
            "sodium",
            vec![simple(
                "sodium",
                vec![dependency("optifine", DependencyKind::Incompatible)],
            )],
        )
        .with("optifine", vec![simple("optifine", vec![])]);

    let plan = drive(
        &catalogue,
        InstalledMods::default(),
        &["sodium", "optifine"],
    );

    assert_eq!(names(&plan), ["sodium"]);
    assert_eq!(
        plan.skipped[0].reason,
        SkipReason::Conflict {
            with: "SODIUM".to_owned()
        }
    );
}

#[test]
fn a_mod_incompatible_with_an_installed_one_is_reported() {
    let catalogue = Catalogue::default().with(
        "sodium",
        vec![simple(
            "sodium",
            vec![dependency("optifine", DependencyKind::Incompatible)],
        )],
    );
    let installed = InstalledMods::new(vec![installed_mod("optifine", "v", InstallReason::Chosen)]);

    let plan = drive(&catalogue, installed, &["sodium"]);

    assert_eq!(plan.entries.len(), 0);
    assert_eq!(
        plan.skipped[0].reason,
        SkipReason::Conflict {
            with: "OPTIFINE".to_owned()
        }
    );
}

#[test]
fn an_installed_mod_that_refuses_the_new_one_blocks_it() {
    let catalogue = Catalogue::default().with("optifine", vec![simple("optifine", vec![])]);
    let mut sodium = installed_mod("sodium", "v", InstallReason::Chosen);
    sodium.incompatible = vec![id("optifine")];

    let plan = drive(&catalogue, InstalledMods::new(vec![sodium]), &["optifine"]);

    assert_eq!(plan.entries.len(), 0);
    assert_eq!(
        plan.skipped[0].reason,
        SkipReason::Conflict {
            with: "SODIUM".to_owned()
        }
    );
}

#[test]
fn a_dependency_that_conflicts_skips_the_mod_that_needed_it() {
    let catalogue = Catalogue::default()
        .with(
            "bad",
            vec![simple(
                "bad",
                vec![dependency("sodium", DependencyKind::Incompatible)],
            )],
        )
        .with(
            "app",
            vec![simple(
                "app",
                vec![dependency("bad", DependencyKind::Required)],
            )],
        );
    let installed = InstalledMods::new(vec![installed_mod("sodium", "v", InstallReason::Chosen)]);

    let plan = drive(&catalogue, installed, &["app"]);

    assert_eq!(plan.entries.len(), 0);
    assert!(matches!(
        plan.skipped[0].reason,
        SkipReason::Conflict { .. }
    ));
}

#[test]
fn the_pinned_version_is_used_when_it_works_with_the_instance() {
    let older = version_of("sodium", "5", 1_000, vec![]);
    let newer = version_of("sodium", "9", 1_000, vec![]);
    let catalogue = Catalogue::default().with("sodium", vec![older.clone(), newer]);
    let mut resolution = Resolution::new(target(), InstalledMods::default());
    let iris = simple(
        "iris",
        vec![Dependency {
            project: Some(id("sodium")),
            version: Some(older.id.clone()),
            kind: DependencyKind::Required,
        }],
    );
    resolution
        .add_root(project("iris"), iris, InstallReason::Chosen)
        .unwrap();
    let need = resolution.next_need().unwrap();

    resolution
        .supply(&need, project("sodium"), catalogue.versions("sodium"))
        .unwrap();

    let plan = resolution.into_plan();
    assert_eq!(plan.entries[1].version.id, older.id);
}

#[test]
fn the_best_version_is_used_when_the_pinned_one_does_not_work_with_the_instance() {
    let mut pinned = version_of("sodium", "5", 1_000, vec![]);
    pinned.game_versions = vec![VersionId::parse("1.19.4").unwrap()];
    let newer = version_of("sodium", "9", 1_000, vec![]);
    let mut resolution = Resolution::new(target(), InstalledMods::default());
    let iris = simple(
        "iris",
        vec![Dependency {
            project: Some(id("sodium")),
            version: Some(pinned.id.clone()),
            kind: DependencyKind::Required,
        }],
    );
    resolution
        .add_root(project("iris"), iris, InstallReason::Chosen)
        .unwrap();
    let need = resolution.next_need().unwrap();

    resolution
        .supply(&need, project("sodium"), &[pinned, newer.clone()])
        .unwrap();

    assert_eq!(resolution.into_plan().entries[1].version.id, newer.id);
}

#[test]
fn a_dependency_that_names_only_a_version_is_handed_to_the_use_case_to_identify() {
    let mut resolution = Resolution::new(target(), InstalledMods::default());
    let by_version = Dependency {
        project: None,
        version: Some(ModVersionId::parse("v9").unwrap()),
        kind: DependencyKind::Required,
    };
    resolution
        .add_root(
            project("app"),
            simple("app", vec![by_version]),
            InstallReason::Chosen,
        )
        .unwrap();

    let need = resolution.next_need().unwrap();

    assert_eq!(need.project, None);
    assert_eq!(need.version, Some(ModVersionId::parse("v9").unwrap()));
    assert_eq!(need.required_by, id("app"));
}

#[test]
fn an_installed_older_version_is_replaced_and_the_same_version_is_kept() {
    let catalogue = Catalogue::default()
        .with("lithium", vec![simple("lithium", vec![])])
        .with("sodium", vec![simple("sodium", vec![])]);
    let installed = InstalledMods::new(vec![
        installed_mod("lithium", "lithium-0", InstallReason::Chosen),
        installed_mod("sodium", "sodium-1", InstallReason::Chosen),
    ]);

    let plan = drive(&catalogue, installed, &["lithium", "sodium"]);

    assert_eq!(
        plan.entries[0].action,
        PlanAction::Replace {
            replaces: ModVersionId::parse("lithium-0").unwrap()
        }
    );
    assert_eq!(plan.entries[1].action, PlanAction::Keep);
    assert_eq!(plan.download_bytes(), 1_000);
    assert!(plan.has_downloads());
}

#[test]
fn a_plan_of_kept_mods_downloads_nothing() {
    let catalogue = Catalogue::default().with("sodium", vec![simple("sodium", vec![])]);
    let installed = InstalledMods::new(vec![installed_mod(
        "sodium",
        "sodium-1",
        InstallReason::Chosen,
    )]);

    let plan = drive(&catalogue, installed, &["sodium"]);

    assert!(!plan.has_downloads());
    assert_eq!(plan.download_bytes(), 0);
}

#[test]
fn reinstalling_a_dependency_as_chosen_keeps_it_and_promotes_it() {
    let catalogue = Catalogue::default().with("sodium", vec![simple("sodium", vec![])]);
    let installed = InstalledMods::new(vec![installed_mod(
        "sodium",
        "sodium-1",
        InstallReason::Dependency,
    )]);

    let plan = drive(&catalogue, installed, &["sodium"]);

    assert_eq!(plan.entries[0].action, PlanAction::Keep);
    assert_eq!(plan.entries[0].reason, InstallReason::Chosen);
}

#[test]
fn updating_a_chosen_mod_never_demotes_it() {
    let mut resolution = Resolution::new(
        target(),
        InstalledMods::new(vec![installed_mod("sodium", "old", InstallReason::Chosen)]),
    );

    resolution
        .add_root(
            project("sodium"),
            simple("sodium", vec![]),
            InstallReason::Dependency,
        )
        .unwrap();

    assert_eq!(
        resolution.into_plan().entries[0].reason,
        InstallReason::Chosen
    );
}

#[test]
fn a_version_that_does_not_work_with_the_target_is_never_added_as_a_root() {
    let mut other = simple("a", vec![]);
    other.loaders = Vec::new();
    let mut resolution = Resolution::new(target(), InstalledMods::default());

    let result = resolution.add_root(project("a"), other, InstallReason::Chosen);

    assert_eq!(result, Err(SkipReason::NoCompatibleVersion));
}
