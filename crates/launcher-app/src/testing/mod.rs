//! In-memory fakes of the ports, and the contract tests every implementation must pass.
//!
//! Only compiled for this crate's own tests or when the `testing` feature is enabled, so they
//! never reach a release build.

mod asset_index_source;
pub mod contract;
mod downloads;
mod game_logs;
mod game_process;
mod java_runtime_source;
pub mod mod_data;
mod mod_loader;
pub mod mod_loader_contract;
mod mod_source;
pub mod mod_source_contract;
mod mods;
mod natives;
pub mod process_contract;
mod progress;
mod runtime_files;
mod settings;
mod sleeper;
pub mod store_contract;
mod stores;
mod version_catalog;
mod version_source;

pub use asset_index_source::InMemoryAssetIndexSource;
pub use downloads::{FakeDownloader, FakeSha1, InMemoryDisk};
pub use game_logs::{InMemoryGameLogs, LogSubject, check_game_log_store_contract};
pub use game_process::{Script, ScriptedGameLauncher, ScriptedProcess};
pub use java_runtime_source::InMemoryJavaRuntimeSource;
pub use mod_loader::{FAKE_LIBRARY_REPOSITORY, FAKE_MAIN_CLASS, InMemoryModLoader};
pub use mod_source::InMemoryModSource;
pub use mods::{
    InMemoryModFiles, InMemoryModIcons, InMemoryModsStore, InMemoryRecipes, ModsDamage,
};
pub use natives::RecordingNativesExtractor;
pub use progress::{ManualClock, RecordedEvent, RecordingProgress};
pub use runtime_files::RecordingRuntimeFiles;
pub use settings::{
    FixedSystemLocale, FixedSystemMemory, InMemorySettingsStore, RecordingGameFolderCopier,
};
pub use sleeper::FakeSleeper;
pub use stores::{
    FixedWallClock, InMemoryAccountStore, InMemoryInstances, NEWER_SCHEMA, RecordingLegacyFolders,
    SequentialIds,
};
pub use version_catalog::InMemoryVersionCatalog;
pub use version_source::InMemoryVersionSource;

#[cfg(test)]
mod tests {
    use launcher_domain::launch::LaunchCommand;

    use super::*;

    #[tokio::test]
    async fn the_scripted_launcher_honours_the_game_launcher_contract() {
        let command =
            |program: &str| LaunchCommand::new(program.to_owned(), Vec::new(), "game".to_owned());
        let launcher = ScriptedGameLauncher::new()
            .program("talking", Script::exiting(&["out"], &["err"], 3))
            .program("waiting", Script::waiting());
        process_contract::check_game_launcher_contract(process_contract::ProcessSubject {
            launcher,
            talking: command("talking"),
            waiting: command("waiting"),
            missing: command("missing"),
        })
        .await;
    }

    #[test]
    fn the_in_memory_instances_honour_the_repository_contract() {
        store_contract::check_instance_repository_contract(|| {
            // Leaked so the store and its planter can share it; it lives as long as the test.
            let store: &'static InMemoryInstances = Box::leak(Box::new(InMemoryInstances::new()));
            store_contract::StoreSubject {
                store,
                plant: move |id: &launcher_domain::instance::InstanceId, damage| {
                    store.plant(id, damage);
                },
                keep_alive: (),
            }
        });
    }

    #[test]
    fn the_in_memory_account_store_honours_its_contract() {
        store_contract::check_account_store_contract(|| {
            let store: &'static InMemoryAccountStore =
                Box::leak(Box::new(InMemoryAccountStore::new()));
            store_contract::StoreSubject {
                store,
                plant: move |damage| store.plant(damage),
                keep_alive: (),
            }
        });
    }

    #[test]
    fn the_in_memory_game_logs_honour_the_store_contract() {
        check_game_log_store_contract(|| {
            let store = InMemoryGameLogs::new();
            let reader = store.clone();
            LogSubject {
                store,
                read: move |instance: &launcher_domain::instance::InstanceId| {
                    reader.files(instance)
                },
                keep_alive: (),
            }
        });
    }

    #[test]
    fn the_in_memory_settings_store_honours_its_contract() {
        store_contract::check_settings_store_contract(|| {
            let store: &'static InMemorySettingsStore =
                Box::leak(Box::new(InMemorySettingsStore::new()));
            store_contract::StoreSubject {
                store,
                plant: move |damage| store.plant(damage),
                keep_alive: (),
            }
        });
    }

    #[tokio::test]
    async fn the_in_memory_mod_loader_honours_its_contract() {
        use launcher_domain::loader::{LoaderBuild, LoaderKind, LoaderVersion};
        use launcher_domain::version::VersionId;

        let id = |raw: &str| VersionId::parse(raw).unwrap_or_else(|_| unreachable!());
        let build = |raw: &str, is_stable| LoaderBuild {
            version: LoaderVersion::parse(raw).unwrap_or_else(|_| unreachable!()),
            is_stable,
        };
        let loader = InMemoryModLoader::new(
            LoaderKind::Fabric,
            vec![id("1.20.1"), id("1.16.5")],
            vec![build("0.20.1", true), build("0.20.0", false)],
        );

        mod_loader_contract::check_mod_loader_installer_contract(
            mod_loader_contract::ModLoaderSubject {
                loader,
                supported: id("1.20.1"),
                unsupported: id("1.7.10"),
            },
        )
        .await;
    }

    #[tokio::test]
    async fn the_in_memory_mod_source_honours_its_contract() {
        use launcher_domain::loader::LoaderKind;
        use launcher_domain::mods::{ModTarget, ModVersionId, ProjectId};
        use launcher_domain::version::VersionId;

        let target = |game: &str| {
            ModTarget::new(VersionId::parse(game).unwrap(), LoaderKind::Fabric).unwrap()
        };
        let source = InMemoryModSource::new()
            .with_project(
                mod_data::project("sodium"),
                vec![mod_data::release("sodium", "1", Vec::new())],
            )
            .with_project(
                mod_data::project("lithium"),
                vec![mod_data::release("lithium", "1", Vec::new())],
            );

        mod_source_contract::check_mod_source_contract(mod_source_contract::ModSourceSubject {
            source,
            known: ProjectId::parse("sodium").unwrap(),
            known_search: "sodium".to_owned(),
            unknown: ProjectId::parse("nothing-here").unwrap(),
            unknown_version: ModVersionId::parse("nothing-here-1").unwrap(),
            target: target("1.20.1"),
            unsupported: target("1.7.10"),
        })
        .await;
    }

    #[tokio::test]
    async fn the_fake_downloader_honours_the_downloader_contract() {
        contract::check_downloader_contract(&FakeSha1, |served| {
            let disk = InMemoryDisk::new(FakeSha1);
            let downloader = served.iter().fold(
                FakeDownloader::new(disk.clone()),
                |downloader, (url, content)| downloader.serve(url, content),
            );
            contract::Subject {
                downloader,
                files: disk,
                keep_alive: (),
            }
        })
        .await;
    }
}
