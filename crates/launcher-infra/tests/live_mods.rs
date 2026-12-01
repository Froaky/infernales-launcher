//! Installing mods for real: Modrinth, the verified downloader and the disk.
//!
//! These tests use the network, so they are ignored by default and `just check` skips them. Run
//! them by hand when changing how mods are installed:
//!
//! ```text
//! cargo test -p launcher-infra --test live_mods -- --ignored --nocapture
//! ```
//!
//! They only touch a temporary folder.

#![allow(
    clippy::unwrap_used,
    reason = "a failure must stop the test, and the data it reads is what the test just wrote"
)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use launcher_app::activity::InstanceActivity;
use launcher_app::cancellation::CancellationToken;
use launcher_app::ports::{InstanceModsStore, ProgressEvent, ProgressSink};
use launcher_app::retry::{RetryPolicy, RetryingDownloader};
use launcher_app::testing::store_contract::sample_instance;
use launcher_app::testing::{InMemoryInstances, RecordingProgress};
use launcher_app::usecases::{
    IconAddresses, InstallJob, InstallMods, ModPorts, ModRequest, ModsError, PlanMods, RemoveMods,
};
use launcher_domain::instance::{Instance, InstanceId, Loader};
use launcher_domain::integrity::Sha512Hex;
use launcher_domain::loader::LoaderVersion;
use launcher_domain::mods::{InstallReason, OrphanPolicy, ProjectId};
use launcher_domain::network::AllowedHosts;
use launcher_domain::version::VersionId;
use launcher_infra::download::HttpDownloader;
use launcher_infra::http::client_for;
use launcher_infra::mod_files::LocalModFiles;
use launcher_infra::modrinth::ModrinthSource;
use launcher_infra::mods_store::JsonModsStore;
use launcher_infra::recipes::EmbeddedRecipes;
use launcher_infra::time::{SystemClock, TokioSleeper};
use launcher_infra::transport::ReqwestTransport;
use sha2::{Digest, Sha512};

/// A folder under the system temporary directory, removed when dropped.
struct TempFolder(PathBuf);

impl TempFolder {
    fn new() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let unique = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("infernales-live-{}-{unique}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }

    /// Every file under the folder, relative to it with `/` separators, sorted.
    fn files(&self) -> Vec<String> {
        fn walk(root: &Path, folder: &Path, files: &mut Vec<String>) {
            for entry in std::fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk(root, &path, files);
                } else {
                    let relative = path.strip_prefix(root).unwrap();
                    files.push(relative.to_string_lossy().replace('\\', "/"));
                }
            }
        }
        let mut files = Vec::new();
        walk(&self.0, &self.0, &mut files);
        files.sort();
        files
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn instance() -> Instance {
    Instance {
        version: VersionId::parse("1.20.1").unwrap(),
        loader: Loader::Fabric {
            loader_version: LoaderVersion::parse("0.20.1").unwrap(),
        },
        ..sample_instance(1)
    }
}

fn id() -> InstanceId {
    InstanceId::from_bits(1)
}

fn slug(raw: &str) -> ProjectId {
    ProjectId::parse(raw).unwrap()
}

struct Live {
    data: TempFolder,
    instances: InMemoryInstances,
    source: ModrinthSource,
    store: JsonModsStore,
    files: LocalModFiles,
    recipes: EmbeddedRecipes,
    downloader: RetryingDownloader<HttpDownloader<ReqwestTransport>, TokioSleeper>,
}

impl Live {
    fn new() -> Self {
        let data = TempFolder::new();
        let allowed = AllowedHosts::official();
        let transport = ReqwestTransport::new(client_for(&allowed).unwrap());
        Self {
            instances: InMemoryInstances::with([instance()]),
            source: ModrinthSource::with_parts(
                transport.clone(),
                allowed.clone(),
                TokioSleeper,
                SystemClock::new(),
            ),
            store: JsonModsStore::new(data.path()),
            files: LocalModFiles::new(data.path()),
            recipes: EmbeddedRecipes::load().unwrap(),
            downloader: RetryingDownloader::new(
                HttpDownloader::new(transport, allowed, data.path()),
                TokioSleeper,
                RetryPolicy::default(),
            ),
            data,
        }
    }

    fn installer(
        &self,
    ) -> InstallMods<
        &InMemoryInstances,
        &ModrinthSource,
        &JsonModsStore,
        &LocalModFiles,
        &EmbeddedRecipes,
        &RetryingDownloader<HttpDownloader<ReqwestTransport>, TokioSleeper>,
    > {
        let planner = PlanMods::new(
            ModPorts {
                instances: &self.instances,
                source: &self.source,
                store: &self.store,
                files: &self.files,
                recipes: &self.recipes,
            },
            IconAddresses::new(),
        );
        InstallMods::new(planner, &self.downloader)
    }

    async fn install(
        &self,
        request: &ModRequest,
        progress: &impl ProgressSink,
        cancel: &CancellationToken,
    ) -> Result<launcher_app::usecases::ModInstallReport, ModsError> {
        let job = InstallJob {
            instance: &id(),
            request,
            progress,
            cancel,
        };
        self.installer().execute(&job).await
    }

    /// Every installed file has exactly the SHA-512 and size recorded from Modrinth, and no
    /// half-downloaded file is left anywhere.
    fn assert_files_match_their_records(&self, list: &launcher_domain::mods::InstalledMods) {
        for kept in list.all() {
            let path = self
                .data
                .path()
                .join("instances/0000000000000001/game/mods")
                .join(kept.file_name.as_str());
            let bytes = std::fs::read(&path).unwrap();
            assert_eq!(bytes.len() as u64, kept.size);
            let digest = Sha512Hex::from_bytes(Sha512::digest(&bytes).into());
            assert_eq!(digest, kept.sha512);
        }
        assert!(!self.data.files().iter().any(|file| file.contains(".part")));
    }

    fn assert_removing_is_blocked(&self, project: &ProjectId) {
        let remover = RemoveMods::new(
            &self.instances,
            &self.store,
            &self.files,
            InstanceActivity::new(),
        );
        let result = remover.execute(&id(), std::slice::from_ref(project), OrphanPolicy::Keep);
        assert!(matches!(result, Err(ModsError::RemovalBlocked(_))));
    }

    fn mods_folder_files(&self) -> Vec<String> {
        self.data
            .files()
            .into_iter()
            .filter(|file| file.contains("/game/mods/"))
            .collect()
    }
}

/// Cancels the install as soon as bytes arrive, like the player pressing cancel mid-download.
struct CancelWhenBytesArrive {
    cancel: CancellationToken,
    seen: AtomicU64,
}

impl ProgressSink for CancelWhenBytesArrive {
    fn report(&self, event: &ProgressEvent<'_>) {
        self.seen.store(event.bytes_done, Ordering::Relaxed);
        if event.bytes_done > 0 {
            self.cancel.cancel();
        }
    }
}

#[tokio::test]
#[ignore = "uses the network"]
async fn cancelling_a_real_install_in_the_middle_leaves_no_file_and_no_record() {
    let live = Live::new();
    let cancel = CancellationToken::new();
    let progress = CancelWhenBytesArrive {
        cancel: cancel.clone(),
        seen: AtomicU64::new(0),
    };

    let result = live
        .install(
            &ModRequest::Recipe("smooth-performance".to_owned()),
            &progress,
            &cancel,
        )
        .await;

    assert_eq!(result, Err(ModsError::Cancelled));
    assert!(
        progress.seen.load(Ordering::Relaxed) > 0,
        "some bytes did arrive"
    );
    let left: Vec<String> = live.data.files();
    assert_eq!(
        left,
        Vec::<String>::new(),
        "no jar, no .part, no staging, no mods.json"
    );
}

#[tokio::test]
#[ignore = "uses the network"]
async fn installs_iris_with_sodium_verified_idempotently_and_blocks_removing_sodium() {
    let live = Live::new();
    let request = ModRequest::Projects(vec![slug("iris")]);

    let report = live
        .install(
            &request,
            &RecordingProgress::new(),
            &CancellationToken::new(),
        )
        .await
        .unwrap();

    let titles: Vec<&str> = report.mods.iter().map(|m| m.title.as_str()).collect();
    assert_eq!(titles, ["Iris Shaders", "Sodium"]);
    let list = live.store.load(&id()).unwrap();
    assert_eq!(
        list.get(&slug("YL57xq9U")).unwrap().reason,
        InstallReason::Chosen
    );
    assert_eq!(
        list.get(&slug("AANobbMI")).unwrap().reason,
        InstallReason::Dependency
    );
    live.assert_files_match_their_records(&list);

    // Again: nothing to download, nothing changes.
    let again = live
        .install(
            &request,
            &RecordingProgress::new(),
            &CancellationToken::new(),
        )
        .await
        .unwrap();
    assert_eq!(again.downloaded_bytes, 0);
    assert_eq!(live.store.load(&id()).unwrap(), list);

    // Sodium cannot go while Iris needs it.
    live.assert_removing_is_blocked(&slug("AANobbMI"));
    assert_eq!(live.mods_folder_files().len(), 2);
}
