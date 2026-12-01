//! The `mods` command: builds the real adapters, runs the mod use cases and prints what they
//! decide. No rules live here. It is the bench to try mods end to end without the window.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use launcher_app::cancellation::CancellationToken;
use launcher_app::ports::{InstanceEntry, InstanceRepository};
use launcher_app::progress::ThrottledProgress;
use launcher_app::retry::{RetryPolicy, RetryingDownloader};
use launcher_app::usecases::{
    GetModIcon, IconAddresses, InstallJob, InstallMods, ListInstanceMods, ListRecipes, ModPorts,
    ModRequest, PlanModRemoval, PlanMods, RemoveMods, SearchMods, SearchQuery,
};
use launcher_domain::instance::Instance;
use launcher_domain::mods::OrphanPolicy;
use launcher_domain::network::AllowedHosts;
use launcher_infra::app_paths::AppPaths;
use launcher_infra::download::HttpDownloader;
use launcher_infra::http::client_for;
use launcher_infra::instance_store::JsonInstanceRepository;
use launcher_infra::mod_files::LocalModFiles;
use launcher_infra::mod_icons::DiskModIcons;
use launcher_infra::modrinth::ModrinthSource;
use launcher_infra::mods_store::JsonModsStore;
use launcher_infra::recipes::EmbeddedRecipes;
use launcher_infra::time::{SystemClock, TokioSleeper};
use launcher_infra::transport::ReqwestTransport;

use crate::mods_args::{ModsAction, ModsCommand};
use crate::mods_print as print;
use crate::progress_printer::TextProgress;

/// Everything the mod use cases read and write, over one data folder.
struct World {
    instances: JsonInstanceRepository,
    source: ModrinthSource,
    store: JsonModsStore,
    files: LocalModFiles,
    recipes: EmbeddedRecipes,
    icons: DiskModIcons,
    downloader: RetryingDownloader<HttpDownloader<ReqwestTransport>, TokioSleeper>,
    addresses: IconAddresses,
}

impl World {
    fn new(data: &Path) -> Result<Self, Box<dyn Error>> {
        let allowed = AllowedHosts::official();
        let transport = ReqwestTransport::new(client_for(&allowed)?);
        Ok(Self {
            instances: JsonInstanceRepository::new(data),
            source: ModrinthSource::with_parts(
                transport.clone(),
                allowed.clone(),
                TokioSleeper,
                SystemClock::new(),
            ),
            store: JsonModsStore::new(data),
            files: LocalModFiles::new(data),
            recipes: EmbeddedRecipes::load()?,
            icons: DiskModIcons::with_transport(transport.clone(), allowed.clone(), data),
            downloader: RetryingDownloader::new(
                HttpDownloader::new(transport, allowed, data),
                TokioSleeper,
                RetryPolicy::default(),
            ),
            addresses: IconAddresses::new(),
        })
    }

    fn planner(
        &self,
    ) -> PlanMods<
        &JsonInstanceRepository,
        &ModrinthSource,
        &JsonModsStore,
        &LocalModFiles,
        &EmbeddedRecipes,
    > {
        PlanMods::new(
            ModPorts {
                instances: &self.instances,
                source: &self.source,
                store: &self.store,
                files: &self.files,
                recipes: &self.recipes,
            },
            self.addresses.clone(),
        )
    }
}

/// Runs `mods` and turns the outcome into an exit code.
pub async fn run(command: &ModsCommand) -> ExitCode {
    match execute(command).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("\nerror: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn execute(command: &ModsCommand) -> Result<(), Box<dyn Error>> {
    let data = data_folder(command.dir.as_deref())?;
    let world = World::new(&data)?;
    if let ModsAction::Recipes = command.action {
        print::recipes(ListRecipes::new(&world.recipes).execute());
        return Ok(());
    }
    let key = command.instance.as_deref().unwrap_or_default();
    let instance = find_instance(&world.instances, key)?;
    println!("instance     {} ({})", instance.name.as_str(), instance.id);
    println!("data folder  {}", data.display());
    match &command.action {
        ModsAction::Search {
            text,
            order,
            offset,
            limit,
        } => search(&world, &instance, text, (*order, *offset, *limit)).await,
        ModsAction::Request { request, dry_run } => {
            request_mods(&world, &instance, request, *dry_run).await
        }
        ModsAction::List => list(&world, &instance),
        ModsAction::Remove { projects, orphans } => remove(&world, &instance, projects, *orphans),
        ModsAction::Recipes => Ok(()),
    }
}

async fn search(
    world: &World,
    instance: &Instance,
    text: &str,
    (order, offset, limit): (launcher_domain::mods::search::SortOrder, u32, u32),
) -> Result<(), Box<dyn Error>> {
    let use_case = SearchMods::new(
        &world.instances,
        &world.source,
        &world.store,
        world.addresses.clone(),
    );
    let query = SearchQuery {
        text,
        order,
        offset,
        limit,
    };
    let results = use_case.execute(&instance.id, query).await?;
    print::search(&results);
    if let Some(first) = results.page.hits.first() {
        // Proves the icon path end to end: downloaded once, then served from the cache.
        let icon = GetModIcon::new(&world.source, &world.icons, world.addresses.clone());
        match icon.execute(&first.id).await {
            Ok(url) => println!("icon of {}: {} bytes as a data: URL", first.slug, url.len()),
            Err(error) => println!("icon of {}: {error}", first.slug),
        }
    }
    Ok(())
}

/// Shows what the request would do and, unless `dry_run`, does it. Ctrl+C while files download
/// stops the install and leaves nothing behind.
async fn request_mods(
    world: &World,
    instance: &Instance,
    request: &ModRequest,
    dry_run: bool,
) -> Result<(), Box<dyn Error>> {
    let cancel = CancellationToken::new();
    let plan = world
        .planner()
        .execute(&instance.id, request, &cancel)
        .await?;
    print::plan(&plan);
    if dry_run {
        return Ok(());
    }
    let progress = ThrottledProgress::new(TextProgress, SystemClock::new());
    let job = InstallJob {
        instance: &instance.id,
        request,
        progress: &progress,
        cancel: &cancel,
    };
    let installer = InstallMods::new(world.planner(), &world.downloader);
    let installing = installer.execute(&job);
    tokio::pin!(installing);
    let report = tokio::select! {
        report = &mut installing => report?,
        _ = tokio::signal::ctrl_c() => {
            cancel.cancel();
            installing.await?
        }
    };
    print::report(&report);
    Ok(())
}

fn list(world: &World, instance: &Instance) -> Result<(), Box<dyn Error>> {
    let overview = ListInstanceMods::new(&world.instances, &world.store, &world.files)
        .execute(&instance.id)?;
    print::overview(&overview);
    Ok(())
}

fn remove(
    world: &World,
    instance: &Instance,
    projects: &[launcher_domain::mods::ProjectId],
    orphans: OrphanPolicy,
) -> Result<(), Box<dyn Error>> {
    let preview =
        PlanModRemoval::new(&world.instances, &world.store).execute(&instance.id, projects)?;
    print::removal(&preview);
    let remover = RemoveMods::new(
        &world.instances,
        &world.store,
        &world.files,
        launcher_app::activity::InstanceActivity::new(),
    );
    let report = remover.execute(&instance.id, projects, orphans)?;
    let gone: Vec<String> = report.removed.iter().map(ToString::to_string).collect();
    println!("removed      {}", gone.join(", "));
    Ok(())
}

/// The instance whose identifier or name is `key`. A name that several instances share is
/// refused: say which one with its identifier.
fn find_instance(
    repository: &JsonInstanceRepository,
    key: &str,
) -> Result<Instance, Box<dyn Error>> {
    let mut found: Vec<Instance> = repository
        .list()?
        .into_iter()
        .filter_map(|entry| match entry {
            InstanceEntry::Readable(instance) => Some(instance),
            InstanceEntry::Broken { .. } => None,
        })
        .filter(|instance| instance.id.as_str() == key || instance.name.as_str() == key)
        .collect();
    match found.len() {
        0 => Err(format!("there is no instance `{key}`").into()),
        1 => Ok(found.remove(0)),
        _ => Err(format!("several instances are named `{key}`: use their identifier").into()),
    }
}

fn data_folder(dir: Option<&Path>) -> Result<PathBuf, Box<dyn Error>> {
    let paths = match dir {
        Some(dir) => AppPaths::at(dir),
        None => AppPaths::from_environment()?,
    };
    Ok(std::path::absolute(paths.data_dir())?)
}
