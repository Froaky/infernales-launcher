//! Tests of the mod use cases, over the in-memory fakes.

use launcher_domain::instance::{Instance, InstanceId, Loader};
use launcher_domain::loader::LoaderVersion;
use launcher_domain::mods::recipe::{Localized, Recipe};
use launcher_domain::mods::search::SortOrder;
use launcher_domain::mods::{
    DependencyKind, InstallReason, ModFileName, OrphanPolicy, ProjectId, SkipReason,
};
use launcher_domain::version::VersionId;

use super::*;
use crate::activity::{Busy, InstanceActivity};
use crate::cancellation::CancellationToken;
use crate::ports::{
    DownloadError, IconError, InstanceModsStore, ModFiles, ModSourceError, ModsStoreError, Stage,
};
use crate::testing::mod_data::{dependency, jar_content, jar_url, project, release};
use crate::testing::store_contract::sample_instance;
use crate::testing::{
    FakeDownloader, FakeSha1, InMemoryDisk, InMemoryInstances, InMemoryModFiles, InMemoryModIcons,
    InMemoryModSource, InMemoryModsStore, InMemoryRecipes, ModsDamage, RecordingProgress,
};

type Files = InMemoryModFiles<FakeSha1>;

fn id() -> InstanceId {
    InstanceId::from_bits(1)
}

fn slug(raw: &str) -> ProjectId {
    ProjectId::parse(raw).unwrap()
}

fn fabric_1_20_1() -> Instance {
    Instance {
        version: VersionId::parse("1.20.1").unwrap(),
        loader: Loader::Fabric {
            loader_version: LoaderVersion::parse("0.20.1").unwrap(),
        },
        ..sample_instance(1)
    }
}

fn text(raw: &str) -> Localized {
    Localized {
        es: format!("{raw} (es)"),
        en: format!("{raw} (en)"),
    }
}

fn recipe(id: &str, slugs: &[&str]) -> Recipe {
    let mods = slugs
        .iter()
        .map(|slug| ((*slug).to_owned(), text("why")))
        .collect();
    Recipe::new(id, text("name"), text("description"), mods).unwrap()
}

/// The catalogue every test starts from: iris needs sodium, optifine refuses sodium, and
/// lithium has two versions.
fn catalogue() -> InMemoryModSource {
    InMemoryModSource::new()
        .with_project(project("sodium"), vec![release("sodium", "1", vec![])])
        .with_project(
            project("iris"),
            vec![release(
                "iris",
                "1",
                vec![dependency("sodium", DependencyKind::Required)],
            )],
        )
        .with_project(
            project("lithium"),
            vec![
                release("lithium", "1", vec![]),
                release("lithium", "2", vec![]),
            ],
        )
        .with_project(
            project("optifine"),
            vec![release(
                "optifine",
                "1",
                vec![dependency("sodium", DependencyKind::Incompatible)],
            )],
        )
}

const RELEASES: [(&str, &str); 5] = [
    ("sodium", "1"),
    ("iris", "1"),
    ("lithium", "1"),
    ("lithium", "2"),
    ("optifine", "1"),
];

struct World {
    instances: InMemoryInstances,
    source: InMemoryModSource,
    store: InMemoryModsStore,
    disk: InMemoryDisk<FakeSha1>,
    files: Files,
    recipes: InMemoryRecipes,
    icons: IconAddresses,
}

impl World {
    fn new() -> Self {
        Self::with(catalogue(), vec![fabric_1_20_1()])
    }

    fn with(source: InMemoryModSource, instances: Vec<Instance>) -> Self {
        let disk = InMemoryDisk::new(FakeSha1);
        Self {
            instances: InMemoryInstances::with(instances),
            source,
            store: InMemoryModsStore::new(),
            files: InMemoryModFiles::new(disk.clone()),
            disk,
            recipes: InMemoryRecipes::new(vec![
                recipe("smooth", &["sodium", "lithium"]),
                recipe("with-ghost", &["sodium", "ghost-mod"]),
            ]),
            icons: IconAddresses::new(),
        }
    }

    fn downloader(&self) -> FakeDownloader<FakeSha1> {
        RELEASES.iter().fold(
            FakeDownloader::new(self.disk.clone()),
            |downloader, (slug, number)| {
                downloader.serve(&jar_url(slug, number), &jar_content(slug, number))
            },
        )
    }

    fn planner(
        &self,
    ) -> PlanMods<
        &InMemoryInstances,
        &InMemoryModSource,
        &InMemoryModsStore,
        &Files,
        &InMemoryRecipes,
    > {
        PlanMods::new(
            ModPorts {
                instances: &self.instances,
                source: &self.source,
                store: &self.store,
                files: &self.files,
                recipes: &self.recipes,
            },
            self.icons.clone(),
        )
    }

    async fn plan(
        &self,
        request: &ModRequest,
    ) -> Result<launcher_domain::mods::ModInstallPlan, ModsError> {
        self.planner()
            .execute(&id(), request, &CancellationToken::new())
            .await
    }

    async fn install(&self, request: &ModRequest) -> Result<ModInstallReport, ModsError> {
        self.install_with(
            request,
            &RecordingProgress::new(),
            &CancellationToken::new(),
        )
        .await
    }

    async fn install_with(
        &self,
        request: &ModRequest,
        progress: &RecordingProgress,
        cancel: &CancellationToken,
    ) -> Result<ModInstallReport, ModsError> {
        let job = InstallJob {
            instance: &id(),
            request,
            progress,
            cancel,
        };
        InstallMods::new(self.planner(), self.downloader())
            .execute(&job)
            .await
    }

    async fn install_using(
        &self,
        downloader: FakeDownloader<FakeSha1>,
        request: &ModRequest,
    ) -> Result<ModInstallReport, ModsError> {
        let job = InstallJob {
            instance: &id(),
            request,
            progress: &RecordingProgress::new(),
            cancel: &CancellationToken::new(),
        };
        InstallMods::new(self.planner(), downloader)
            .execute(&job)
            .await
    }

    fn remove(&self, projects: &[&str], orphans: OrphanPolicy) -> Result<RemovalReport, ModsError> {
        self.remover(&InstanceActivity::new())
            .execute(&id(), &ids(projects), orphans)
    }

    fn remover(
        &self,
        activity: &InstanceActivity,
    ) -> RemoveMods<&InMemoryInstances, &InMemoryModsStore, &Files> {
        RemoveMods::new(&self.instances, &self.store, &self.files, activity.clone())
    }

    fn installed(&self) -> Vec<(String, InstallReason)> {
        self.store
            .load(&id())
            .unwrap()
            .all()
            .iter()
            .map(|kept| (kept.slug.clone(), kept.reason))
            .collect()
    }
}

fn ids(raw: &[&str]) -> Vec<ProjectId> {
    raw.iter().map(|raw| slug(raw)).collect()
}

fn projects(raw: &[&str]) -> ModRequest {
    ModRequest::Projects(ids(raw))
}

fn strings(raw: &[&str]) -> Vec<String> {
    raw.iter().map(|raw| (*raw).to_owned()).collect()
}

#[tokio::test]
async fn installing_iris_brings_sodium_and_explains_why() {
    let world = World::new();

    let plan = world.plan(&projects(&["iris"])).await.unwrap();

    let names: Vec<_> = plan
        .entries
        .iter()
        .map(|e| e.project.slug.as_str())
        .collect();
    assert_eq!(names, ["iris", "sodium"]);
    assert_eq!(plan.entries[0].reason, InstallReason::Chosen);
    assert_eq!(plan.entries[1].reason, InstallReason::Dependency);
    assert_eq!(plan.entries[1].required_by, [slug("iris")]);
    assert_eq!(
        plan.download_bytes(),
        jar_content("iris", "1").len() as u64 + jar_content("sodium", "1").len() as u64
    );
}

#[tokio::test]
async fn planning_changes_nothing() {
    let world = World::new();

    world.plan(&projects(&["iris"])).await.unwrap();

    assert_eq!(world.disk.paths(), Vec::<String>::new());
    assert_eq!(world.installed(), []);
}

#[tokio::test]
async fn installs_the_mods_and_their_dependencies_and_remembers_why() {
    let world = World::new();
    let progress = RecordingProgress::new();

    let report = world
        .install_with(&projects(&["iris"]), &progress, &CancellationToken::new())
        .await
        .unwrap();

    assert_eq!(world.files.jars(&id()), ["iris-1.jar", "sodium-1.jar"]);
    assert_eq!(
        world.files.content(&id(), "sodium-1.jar"),
        Some(jar_content("sodium", "1"))
    );
    assert_eq!(
        world.installed(),
        [
            ("iris".to_owned(), InstallReason::Chosen),
            ("sodium".to_owned(), InstallReason::Dependency)
        ]
    );
    let list = world.store.load(&id()).unwrap();
    assert_eq!(list.get(&slug("iris")).unwrap().requires, [slug("sodium")]);
    assert_eq!(
        list.get(&slug("iris")).unwrap().size,
        jar_content("iris", "1").len() as u64
    );
    assert_eq!(world.files.staged(&id()), Vec::<String>::new());
    assert!(report.mods.iter().all(|reported| reported.was_downloaded));
    assert_eq!(report.skipped, []);
    assert_eq!(
        progress.stages(),
        [Stage::ResolvingMods, Stage::DownloadingMods]
    );
}

#[tokio::test]
async fn installing_again_downloads_nothing_and_changes_nothing() {
    let world = World::new();
    world.install(&projects(&["iris"])).await.unwrap();
    let before = world.store.load(&id()).unwrap();
    let downloader = world.downloader();

    let report = world
        .install_using(downloader, &projects(&["iris"]))
        .await
        .unwrap();

    assert_eq!(report.downloaded_bytes, 0);
    assert!(report.mods.iter().all(|reported| !reported.was_downloaded));
    assert_eq!(world.store.load(&id()).unwrap(), before);
    assert_eq!(world.files.jars(&id()), ["iris-1.jar", "sodium-1.jar"]);
}

#[tokio::test]
async fn a_second_install_does_not_even_ask_the_downloader() {
    let world = World::new();
    world.install(&projects(&["lithium"])).await.unwrap();
    let downloader = world.downloader();

    let report = world
        .install_using(downloader, &projects(&["lithium"]))
        .await;

    assert_eq!(report.unwrap().downloaded_bytes, 0);
}

#[tokio::test]
async fn cancelling_in_the_middle_leaves_nothing_behind() {
    let world = World::new();
    let cancel = CancellationToken::new();
    let progress = CancelOnFirstReport(cancel.clone());

    let request = projects(&["iris"]);
    let job = InstallJob {
        instance: &id(),
        request: &request,
        progress: &progress,
        cancel: &cancel,
    };

    let result = InstallMods::new(world.planner(), world.downloader())
        .execute(&job)
        .await;

    assert_eq!(result, Err(ModsError::Cancelled));
    assert_eq!(world.files.jars(&id()), Vec::<String>::new());
    assert_eq!(world.files.staged(&id()), Vec::<String>::new());
    assert_eq!(world.installed(), []);
}

/// Cancels the install as soon as something is reported.
struct CancelOnFirstReport(CancellationToken);

impl crate::ports::ProgressSink for CancelOnFirstReport {
    fn report(&self, _: &crate::ports::ProgressEvent<'_>) {
        self.0.cancel();
    }
}

#[tokio::test]
async fn a_file_whose_hash_does_not_match_is_never_installed() {
    let world = World::new();
    let tampered = FakeDownloader::new(world.disk.clone())
        .serve(&jar_url("sodium", "1"), b"something else entirely!!!");

    let result = world.install_using(tampered, &projects(&["sodium"])).await;

    assert!(matches!(
        result,
        Err(ModsError::Download {
            error: DownloadError::SizeMismatch | DownloadError::HashMismatch,
            ..
        })
    ));
    assert_eq!(world.files.jars(&id()), Vec::<String>::new());
    assert_eq!(world.files.staged(&id()), Vec::<String>::new());
    assert_eq!(world.installed(), []);
}

#[tokio::test]
async fn content_of_the_right_size_but_another_hash_is_refused_too() {
    let world = World::new();
    let mut forged = jar_content("sodium", "1");
    forged[0] ^= 0xff;
    let tampered = FakeDownloader::new(world.disk.clone()).serve(&jar_url("sodium", "1"), &forged);

    let result = world.install_using(tampered, &projects(&["sodium"])).await;

    assert!(matches!(
        result,
        Err(ModsError::Download {
            error: DownloadError::HashMismatch,
            ..
        })
    ));
    assert_eq!(world.files.jars(&id()), Vec::<String>::new());
}

#[tokio::test]
async fn a_failure_while_moving_the_files_restores_the_list_and_removes_the_staging() {
    let world = World::new();
    world
        .files
        .fail_publishing(&ModFileName::sanitize("sodium-1.jar").unwrap());

    let result = world.install(&projects(&["iris"])).await;

    assert!(matches!(result, Err(ModsError::Files(_))));
    assert_eq!(world.files.jars(&id()), Vec::<String>::new());
    assert_eq!(world.files.staged(&id()), Vec::<String>::new());
    assert_eq!(world.installed(), []);
}

#[tokio::test]
async fn jars_the_player_put_by_hand_are_listed_and_never_touched_or_overwritten() {
    let world = World::new();
    world
        .files
        .put_jar(&id(), "sodium-1.jar", b"the player's own jar");
    world.files.put_jar(&id(), "MyMod.jar", b"mine");

    world.install(&projects(&["sodium"])).await.unwrap();

    assert_eq!(
        world.files.content(&id(), "sodium-1.jar"),
        Some(b"the player's own jar".to_vec())
    );
    assert_eq!(
        world.files.content(&id(), "sodium-1-2.jar"),
        Some(jar_content("sodium", "1"))
    );
    let overview = ListInstanceMods::new(&world.instances, &world.store, &world.files)
        .execute(&id())
        .unwrap();
    let external: Vec<_> = overview
        .external
        .iter()
        .map(|jar| jar.name.as_str())
        .collect();
    assert_eq!(external, ["MyMod.jar", "sodium-1.jar"]);
    assert_eq!(overview.installed.len(), 1);
    assert!(overview.installed[0].is_present);
}

#[tokio::test]
async fn a_mod_that_refuses_an_installed_one_is_reported_and_not_installed() {
    let world = World::new();
    world.install(&projects(&["sodium"])).await.unwrap();

    let result = world.install(&projects(&["optifine"])).await;

    let Err(ModsError::NothingToInstall { skipped }) = result else {
        unreachable!("{result:?}")
    };
    assert_eq!(skipped.len(), 1);
    assert_eq!(
        skipped[0].reason,
        SkipReason::Conflict {
            with: "SODIUM".to_owned()
        }
    );
    assert_eq!(world.files.jars(&id()), ["sodium-1.jar"]);
}

#[tokio::test]
async fn a_mod_with_nothing_for_the_instance_version_is_rejected_with_its_reason() {
    let source = InMemoryModSource::new().with_project(project("old-mod"), {
        let mut only_for_1_12 = release("old-mod", "1", vec![]);
        only_for_1_12.game_versions = vec![VersionId::parse("1.12.2").unwrap()];
        vec![only_for_1_12]
    });
    let world = World::with(source, vec![fabric_1_20_1()]);

    let result = world.install(&projects(&["old-mod"])).await;

    let Err(ModsError::NothingToInstall { skipped }) = result else {
        unreachable!("{result:?}")
    };
    assert_eq!(skipped[0].reason, SkipReason::NoCompatibleVersion);
    assert_eq!(skipped[0].project, slug("old-mod"));
    assert_eq!(world.files.jars(&id()), Vec::<String>::new());
}

#[tokio::test]
async fn a_recipe_installs_what_exists_and_reports_what_does_not() {
    let world = World::new();

    let report = world
        .install(&ModRequest::Recipe("with-ghost".to_owned()))
        .await
        .unwrap();

    assert_eq!(world.files.jars(&id()), ["sodium-1.jar"]);
    assert_eq!(report.skipped.len(), 1);
    assert_eq!(report.skipped[0].project, slug("ghost-mod"));
    assert_eq!(report.skipped[0].reason, SkipReason::NotFound);
}

#[tokio::test]
async fn a_recipe_installs_every_one_of_its_mods() {
    let world = World::new();

    world
        .install(&ModRequest::Recipe("smooth".to_owned()))
        .await
        .unwrap();

    assert_eq!(world.files.jars(&id()), ["lithium-2.jar", "sodium-1.jar"]);
    assert_eq!(
        world.installed(),
        [
            ("sodium".to_owned(), InstallReason::Chosen),
            ("lithium".to_owned(), InstallReason::Chosen)
        ]
    );
}

#[tokio::test]
async fn an_unknown_recipe_is_an_error() {
    let world = World::new();

    let result = world.plan(&ModRequest::Recipe("nope".to_owned())).await;

    assert_eq!(result, Err(ModsError::UnknownRecipe("nope".to_owned())));
}

#[tokio::test]
async fn an_instance_without_a_loader_cannot_have_mods() {
    let world = World::with(catalogue(), vec![sample_instance(1)]);

    let result = world.plan(&projects(&["sodium"])).await;

    assert_eq!(result, Err(ModsError::NoLoader));
}

#[tokio::test]
async fn asking_for_too_many_mods_at_once_is_refused() {
    let world = World::new();
    let many: Vec<String> = (0..17).map(|n| format!("mod{n}")).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();

    let result = world.plan(&projects(&many)).await;

    assert_eq!(result, Err(ModsError::TooManyRequested { max: 16 }));
}

#[tokio::test]
async fn a_source_that_fails_stops_everything_and_installs_nothing() {
    let world = World::with(
        InMemoryModSource::failing(ModSourceError::Unreachable),
        vec![fabric_1_20_1()],
    );

    let result = world.install(&projects(&["sodium"])).await;

    assert_eq!(result, Err(ModsError::Source(ModSourceError::Unreachable)));
    assert_eq!(world.files.jars(&id()), Vec::<String>::new());
}

#[tokio::test]
async fn a_mod_whose_file_was_deleted_is_downloaded_again() {
    let world = World::new();
    world.install(&projects(&["lithium"])).await.unwrap();
    world
        .files
        .remove(&id(), &[ModFileName::sanitize("lithium-2.jar").unwrap()])
        .unwrap();
    let overview = ListInstanceMods::new(&world.instances, &world.store, &world.files)
        .execute(&id())
        .unwrap();
    assert!(!overview.installed[0].is_present);

    let report = world.install(&projects(&["lithium"])).await.unwrap();

    assert!(report.mods[0].was_downloaded);
    assert_eq!(world.files.jars(&id()), ["lithium-2.jar"]);
}

/// An instance with lithium 1 installed, whose source now also has lithium 2.
async fn world_with_an_outdated_lithium() -> World {
    let world = World::with(
        InMemoryModSource::new().with_project(
            project("lithium"),
            vec![
                release("lithium", "1", vec![]),
                release("lithium", "2", vec![]),
            ],
        ),
        vec![fabric_1_20_1()],
    );
    // Install version 1 only, by installing from a source that has just that one.
    let first = World::with(
        InMemoryModSource::new()
            .with_project(project("lithium"), vec![release("lithium", "1", vec![])]),
        vec![fabric_1_20_1()],
    );
    first.install(&projects(&["lithium"])).await.unwrap();
    let list = first.store.load(&id()).unwrap();
    world.store.save(&id(), &list).unwrap();
    world
        .files
        .put_jar(&id(), "lithium-1.jar", &jar_content("lithium", "1"));
    world
}

#[tokio::test]
async fn updating_replaces_an_older_version_and_removes_its_file() {
    let world = world_with_an_outdated_lithium().await;

    let plan = world
        .plan(&ModRequest::Updates(UpdateScope::All))
        .await
        .unwrap();
    assert_eq!(plan.entries.len(), 1);
    assert!(matches!(
        plan.entries[0].action,
        launcher_domain::mods::PlanAction::Replace { .. }
    ));

    world
        .install(&ModRequest::Updates(UpdateScope::All))
        .await
        .unwrap();

    assert_eq!(world.files.jars(&id()), ["lithium-2.jar"]);
    let list = world.store.load(&id()).unwrap();
    assert_eq!(list.get(&slug("lithium")).unwrap().version_number, "2");
    assert_eq!(
        list.get(&slug("lithium")).unwrap().reason,
        InstallReason::Chosen
    );
}

#[tokio::test]
async fn updating_when_everything_is_current_plans_no_download() {
    let world = World::new();
    world.install(&projects(&["lithium"])).await.unwrap();

    let plan = world
        .plan(&ModRequest::Updates(UpdateScope::All))
        .await
        .unwrap();

    assert!(!plan.has_downloads());
    assert_eq!(plan.skipped, []);
}

#[tokio::test]
async fn an_installed_mod_with_no_version_left_is_up_to_date_not_skipped() {
    let world = World::new();
    world.install(&projects(&["lithium"])).await.unwrap();
    let gone = World::with(InMemoryModSource::new(), vec![fabric_1_20_1()]);
    gone.store
        .save(&id(), &world.store.load(&id()).unwrap())
        .unwrap();
    gone.files.put_jar(&id(), "lithium-2.jar", b"x");

    let plan = gone
        .plan(&ModRequest::Updates(UpdateScope::All))
        .await
        .unwrap();

    assert_eq!(plan.skipped, []);
    assert_eq!(plan.entries.len(), 0);
}

#[tokio::test]
async fn removing_a_mod_that_another_needs_is_refused_and_says_who() {
    let world = World::new();
    world.install(&projects(&["iris"])).await.unwrap();

    let preview = PlanModRemoval::new(&world.instances, &world.store)
        .execute(&id(), &ids(&["sodium"]))
        .unwrap();
    let result = world.remove(&["sodium"], OrphanPolicy::Keep);

    assert_eq!(preview.plan.blocked[0].dependents, [slug("iris")]);
    assert_eq!(preview.names[&slug("iris")], "IRIS");
    let Err(ModsError::RemovalBlocked(blockers)) = result else {
        unreachable!("{result:?}")
    };
    assert_eq!(blockers[0].project, slug("sodium"));
    assert_eq!(world.files.jars(&id()), ["iris-1.jar", "sodium-1.jar"]);
}

#[tokio::test]
async fn removing_the_dependent_offers_the_orphan_and_removes_it_when_asked() {
    let world = World::new();
    world.install(&projects(&["iris"])).await.unwrap();

    let preview = PlanModRemoval::new(&world.instances, &world.store)
        .execute(&id(), &ids(&["iris"]))
        .unwrap();
    assert_eq!(preview.plan.orphans, [slug("sodium")]);

    world.remove(&["iris"], OrphanPolicy::Keep).unwrap();
    assert_eq!(world.files.jars(&id()), ["sodium-1.jar"]);
    assert_eq!(
        world.installed(),
        [("sodium".to_owned(), InstallReason::Dependency)]
    );
}

#[tokio::test]
async fn removing_with_orphans_removes_the_dependencies_nobody_needs() {
    let world = World::new();
    world.install(&projects(&["iris"])).await.unwrap();
    world.files.put_jar(&id(), "MyMod.jar", b"mine");

    let report = world.remove(&["iris"], OrphanPolicy::Remove).unwrap();

    assert_eq!(report.removed, [slug("iris"), slug("sodium")]);
    assert_eq!(world.files.jars(&id()), ["MyMod.jar"]);
    assert_eq!(world.installed(), []);
}

#[tokio::test]
async fn removing_the_dependent_together_with_its_dependency_works() {
    let world = World::new();
    world.install(&projects(&["iris"])).await.unwrap();

    world
        .remove(&["sodium", "iris"], OrphanPolicy::Keep)
        .unwrap();

    assert_eq!(world.files.jars(&id()), Vec::<String>::new());
}

#[tokio::test]
async fn removing_something_that_is_not_installed_is_an_error_and_a_hand_jar_is_never_removed() {
    let world = World::new();
    world.files.put_jar(&id(), "MyMod.jar", b"mine");

    let result = world.remove(&["MyMod"], OrphanPolicy::Keep);

    assert_eq!(result, Err(ModsError::NothingToRemove));
    assert_eq!(world.files.jars(&id()), ["MyMod.jar"]);
}

#[tokio::test]
async fn removing_is_refused_while_the_instance_is_busy() {
    let world = World::new();
    world.install(&projects(&["sodium"])).await.unwrap();
    let activity = InstanceActivity::new();
    let _operation = activity.start_operation(&id()).unwrap();

    let result = world
        .remover(&activity)
        .execute(&id(), &ids(&["sodium"]), OrphanPolicy::Keep);

    assert_eq!(result, Err(ModsError::Busy(Busy::OperationRunning)));
    assert_eq!(world.files.jars(&id()), ["sodium-1.jar"]);
}

#[tokio::test]
async fn a_list_from_a_newer_launcher_is_neither_read_nor_overwritten() {
    let world = World::new();
    world.store.plant(&id(), ModsDamage::Newer);

    let result = world.install(&projects(&["sodium"])).await;

    assert_eq!(
        result,
        Err(ModsError::Store(ModsStoreError::UnsupportedSchema {
            version: 99
        }))
    );
    assert_eq!(world.files.jars(&id()), Vec::<String>::new());
}

#[tokio::test]
async fn searching_marks_what_is_installed_and_remembers_icon_addresses() {
    let world = World::new();
    world.install(&projects(&["sodium"])).await.unwrap();
    let search = SearchMods::new(
        &world.instances,
        &world.source,
        &world.store,
        world.icons.clone(),
    );

    let results = search
        .execute(
            &id(),
            SearchQuery {
                text: "o",
                order: SortOrder::Downloads,
                offset: 0,
                limit: 20,
            },
        )
        .await
        .unwrap();

    assert!(results.page.hits.len() >= 2);
    assert_eq!(results.installed, [slug("sodium")]);
    let icons =
        InMemoryModIcons::new().serving(&slug("sodium"), Ok(InMemoryModIcons::sample_image()));
    let before = world.source.calls().len();
    let url = GetModIcon::new(&world.source, &icons, world.icons.clone())
        .execute(&slug("sodium"))
        .await
        .unwrap();
    assert!(url.starts_with("data:image/png;base64,"));
    assert_eq!(
        world.source.calls().len(),
        before,
        "the address was already known"
    );
    assert_eq!(
        icons.fetches(),
        ["https://cdn.modrinth.com/data/sodium/icon.png"]
    );
}

#[tokio::test]
async fn an_icon_is_downloaded_once_and_then_served_from_the_cache() {
    let world = World::new();
    let icons =
        InMemoryModIcons::new().serving(&slug("sodium"), Ok(InMemoryModIcons::sample_image()));
    let use_case = GetModIcon::new(&world.source, &icons, IconAddresses::new());

    use_case.execute(&slug("sodium")).await.unwrap();
    use_case.execute(&slug("sodium")).await.unwrap();

    assert_eq!(icons.fetches().len(), 1);
    assert_eq!(world.source.calls(), ["project:sodium"]);
}

#[tokio::test]
async fn an_icon_that_cannot_be_provided_is_an_error_the_interface_turns_into_a_placeholder() {
    let world = World::new();
    let icons = InMemoryModIcons::new().serving(&slug("sodium"), Err(IconError::NotAnImage));

    let result = GetModIcon::new(&world.source, &icons, IconAddresses::new())
        .execute(&slug("sodium"))
        .await;

    assert_eq!(result, Err(ModsError::Icon(IconError::NotAnImage)));
}

#[tokio::test]
async fn the_detail_shows_the_version_that_would_be_installed_and_what_is_installed() {
    let world = World::new();
    world.install(&projects(&["lithium"])).await.unwrap();

    let detail = GetMod::new(
        &world.instances,
        &world.source,
        &world.store,
        world.icons.clone(),
    )
    .execute(&id(), &slug("lithium"))
    .await
    .unwrap();

    assert_eq!(detail.version.unwrap().number, "2");
    assert_eq!(detail.installed.unwrap().version_number, "2");
    let missing = GetMod::new(
        &world.instances,
        &world.source,
        &world.store,
        world.icons.clone(),
    )
    .execute(&id(), &slug("nothing"))
    .await;
    assert_eq!(missing, Err(ModsError::UnknownProject(slug("nothing"))));
}

#[test]
fn lists_the_recipes_in_order() {
    let world = World::new();

    let recipes = ListRecipes::new(&world.recipes);

    let ids: Vec<_> = recipes.execute().iter().map(Recipe::id).collect();
    assert_eq!(ids, strings(&["smooth", "with-ghost"]));
}
