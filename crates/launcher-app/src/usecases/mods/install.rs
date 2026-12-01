//! Use case: carry out a request — install mods, a recipe, or updates — safely.
//!
//! The order of the steps is what makes an install all-or-nothing:
//!
//! 1. Resolve the request again from the mod source (the interface sent only names).
//! 2. Download every file to a staging folder, each one checked against the SHA-512 and the
//!    size the source published. Nothing has touched the game yet.
//! 3. Write the new `mods.json`.
//! 4. Move the verified files into the `mods` folder, all or nothing; if that fails, the old
//!    `mods.json` is restored.
//! 5. Delete the files of the versions that were replaced.
//!
//! A crash between 3 and 4 leaves records of files that are not there, which the list shows
//! and the next install repairs, instead of files nobody knows about. The staging folder is
//! cleared at the start and at the end of every install.

use std::num::NonZeroUsize;

use launcher_domain::install::layout;
use launcher_domain::install::plan::{ExpectedHash, FileKind, PlannedFile};
use launcher_domain::instance::InstanceId;
use launcher_domain::mods::{
    InstalledMod, InstalledMods, ModFileName, ModInstallPlan, PlanAction, PlanEntry, ProjectId,
    SkippedMod,
};
use launcher_domain::relative_path::RelativePath;

use super::ModsError;
use super::plan::{ModRequest, PlanMods};
use crate::cancellation::CancellationToken;
use crate::ports::{
    Downloader, InstanceModsStore, InstanceRepository, ModFiles, ModSource, ProgressSink,
    RecipeCatalog, Stage, StagedMod,
};
use crate::usecases::file_installer::{
    DEFAULT_CONCURRENCY, Downloading, FileInstallError, InstallationPlan,
};

/// A mod that is installed after a request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportedMod {
    /// The project.
    pub project: ProjectId,
    /// Its name.
    pub title: String,
    /// The version now installed.
    pub version_number: String,
    /// Whether it was downloaded now (`false`: it was already installed as it is).
    pub was_downloaded: bool,
}

/// What a request did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModInstallReport {
    /// Every mod of the plan, installed now or already there.
    pub mods: Vec<ReportedMod>,
    /// The mods that were asked for and left out, with the reason.
    pub skipped: Vec<SkippedMod>,
    /// Bytes downloaded.
    pub downloaded_bytes: u64,
}

/// What an install is asked to do and where it reports. The caller reserves the instance as an
/// operation first (as for installing the game) and passes its cancellation token.
#[derive(Debug)]
pub struct InstallJob<'a, P> {
    /// The instance.
    pub instance: &'a InstanceId,
    /// What to install: projects, a recipe or updates.
    pub request: &'a ModRequest,
    /// Where progress goes.
    pub progress: &'a P,
    /// Stops the install when cancelled.
    pub cancel: &'a CancellationToken,
}

/// Installs the plan of a request.
pub struct InstallMods<R, S, M, F, C, D> {
    planner: PlanMods<R, S, M, F, C>,
    downloader: D,
    concurrency: NonZeroUsize,
}

impl<R, S, M, F, C, D> InstallMods<R, S, M, F, C, D>
where
    R: InstanceRepository,
    S: ModSource,
    M: InstanceModsStore,
    F: ModFiles,
    C: RecipeCatalog,
    D: Downloader,
{
    /// The use case that plans with `planner` and downloads with `downloader`.
    #[must_use]
    pub fn new(planner: PlanMods<R, S, M, F, C>, downloader: D) -> Self {
        Self {
            planner,
            downloader,
            concurrency: DEFAULT_CONCURRENCY,
        }
    }

    /// Carries out the request of `job`.
    ///
    /// # Errors
    /// Returns [`ModsError::Cancelled`] when `cancel` stops it (nothing is left behind),
    /// [`ModsError::NothingToInstall`] when every mod asked for is left out, the failure of a
    /// download (a hash or size that does not match included), or the reason the plan, the
    /// list or the files could not be handled.
    pub async fn execute<P: ProgressSink>(
        &self,
        job: &InstallJob<'_, P>,
    ) -> Result<ModInstallReport, ModsError> {
        let id = job.instance;
        job.progress.stage(Stage::ResolvingMods);
        let plan = self.planner.execute(id, job.request, job.cancel).await?;
        if plan.entries.is_empty() && !plan.skipped.is_empty() {
            return Err(ModsError::NothingToInstall {
                skipped: plan.skipped,
            });
        }
        let outcome = self.apply(job, &plan).await;
        // Whatever happened, no half-downloaded file stays in the staging folder.
        let cleaned = self.planner.ports.files.clear_staging(id);
        let downloaded_bytes = outcome?;
        cleaned?;
        Ok(report(&plan, downloaded_bytes))
    }

    /// Steps 2 to 5. Returns the bytes downloaded.
    async fn apply<P: ProgressSink>(
        &self,
        job: &InstallJob<'_, P>,
        plan: &ModInstallPlan,
    ) -> Result<u64, ModsError> {
        let (id, cancel) = (job.instance, job.cancel);
        let before = self.planner.ports.store.load(id)?;
        let names = self.file_names(id, plan, &before)?;
        self.planner.ports.files.clear_staging(id)?;
        let staged = staging_plan(id, plan, &names)?;
        let downloaded = self.download(&staged.files, job.progress, cancel).await?;
        if cancel.is_cancelled() {
            return Err(ModsError::Cancelled);
        }
        let after = installed_after(plan, &names, &before);
        if after != before {
            self.planner.ports.store.save(id, &after)?;
        }
        if let Err(error) = self.planner.ports.files.publish(id, &staged.moves) {
            // The files did not reach the game: the list must not say they did.
            let _ = self.planner.ports.store.save(id, &before);
            return Err(error.into());
        }
        self.remove_replaced(id, plan, &Applied { before, names })?;
        Ok(downloaded)
    }

    async fn download(
        &self,
        files: &[PlannedFile],
        progress: &impl ProgressSink,
        cancel: &CancellationToken,
    ) -> Result<u64, ModsError> {
        if files.is_empty() {
            return Ok(0);
        }
        progress.stage(Stage::DownloadingMods);
        let plan = InstallationPlan {
            pending: files.to_vec(),
            satisfied: Vec::new(),
        };
        let report = Downloading {
            downloader: &self.downloader,
            concurrency: self.concurrency,
        }
        .download_pending(&plan, progress, cancel)
        .await
        .map_err(|error| match error {
            FileInstallError::Cancelled => ModsError::Cancelled,
            FileInstallError::Download { path, error } => ModsError::Download { path, error },
            FileInstallError::Storage(error) => ModsError::Files(error),
        })?;
        Ok(report.received_bytes)
    }

    /// Deletes the files of the versions this install replaced, unless the new version took
    /// the same name.
    fn remove_replaced(
        &self,
        id: &InstanceId,
        plan: &ModInstallPlan,
        applied: &Applied,
    ) -> Result<(), ModsError> {
        let Applied { before, names } = applied;
        let old: Vec<ModFileName> = plan
            .entries
            .iter()
            .filter(|entry| matches!(entry.action, PlanAction::Replace { .. }))
            .filter_map(|entry| before.get(&entry.project.id))
            .map(|kept| kept.file_name.clone())
            .filter(|name| !names.iter().any(|(_, new)| new == name))
            .collect();
        Ok(self.planner.ports.files.remove(id, &old)?)
    }

    /// The name each downloaded file gets in the `mods` folder: the one the source published,
    /// made safe, and different from every other jar there (the player's own included) and
    /// from the others of this plan.
    fn file_names(
        &self,
        id: &InstanceId,
        plan: &ModInstallPlan,
        before: &InstalledMods,
    ) -> Result<Vec<(ProjectId, ModFileName)>, ModsError> {
        let replaced: Vec<&ProjectId> = plan.downloads().map(|entry| &entry.project.id).collect();
        let mut taken: Vec<ModFileName> = self
            .planner
            .ports
            .files
            .list(id)?
            .iter()
            .filter(|jar| {
                !before.all().iter().any(|kept| {
                    replaced.contains(&&kept.project) && kept.file_name.as_str() == jar.name
                })
            })
            .filter_map(|jar| ModFileName::sanitize(&jar.name).ok())
            .collect();
        let mut names = Vec::new();
        for entry in plan.downloads() {
            let published = ModFileName::sanitize(&entry.file.file_name).map_err(|_| {
                ModsError::NothingToInstall {
                    skipped: Vec::new(),
                }
            })?;
            let name = published.made_unique(&taken);
            taken.push(name.clone());
            names.push((entry.project.id.clone(), name));
        }
        Ok(names)
    }
}

/// The list before the install and the name of each downloaded file.
struct Applied {
    before: InstalledMods,
    names: Vec<(ProjectId, ModFileName)>,
}

/// The files to download and where each goes afterwards.
struct Staged {
    files: Vec<PlannedFile>,
    moves: Vec<StagedMod>,
}

fn staging_plan(
    id: &InstanceId,
    plan: &ModInstallPlan,
    names: &[(ProjectId, ModFileName)],
) -> Result<Staged, ModsError> {
    let folder = layout::instance_mods_staging(id.as_str()).map_err(|_| ModsError::NoLoader)?;
    let mut staged = Staged {
        files: Vec::new(),
        moves: Vec::new(),
    };
    for (position, entry) in plan.downloads().enumerate() {
        let Some((_, name)) = names
            .iter()
            .find(|(project, _)| *project == entry.project.id)
        else {
            continue;
        };
        let leaf = RelativePath::parse_segment(&format!("{position}-{name}"))
            .map_err(|_| ModsError::NoLoader)?;
        let destination = folder.join(&leaf);
        staged.files.push(PlannedFile {
            kind: FileKind::Mod,
            url: entry.file.url.clone(),
            destination: destination.clone(),
            hash: ExpectedHash::Sha512(entry.file.sha512),
            size: Some(entry.file.size),
        });
        staged.moves.push(StagedMod {
            staged: destination,
            name: name.clone(),
        });
    }
    Ok(staged)
}

/// The list `mods.json` holds once the plan is carried out: what was there, with the mods of the
/// plan updated where they were (so installing again changes nothing, order included), and the
/// new ones at the end.
fn installed_after(
    plan: &ModInstallPlan,
    names: &[(ProjectId, ModFileName)],
    before: &InstalledMods,
) -> InstalledMods {
    let record_for = |project: &ProjectId| {
        plan.entries
            .iter()
            .find(|entry| &entry.project.id == project)
            .and_then(|entry| record_of(entry, names, before))
    };
    let mut mods: Vec<InstalledMod> = before
        .all()
        .iter()
        .map(|kept| record_for(&kept.project).unwrap_or_else(|| kept.clone()))
        .collect();
    for entry in &plan.entries {
        if before.get(&entry.project.id).is_none() {
            mods.extend(record_of(entry, names, before));
        }
    }
    InstalledMods::new(mods)
}

fn record_of(
    entry: &PlanEntry,
    names: &[(ProjectId, ModFileName)],
    before: &InstalledMods,
) -> Option<InstalledMod> {
    let file_name = match &entry.action {
        PlanAction::Keep => before.get(&entry.project.id)?.file_name.clone(),
        PlanAction::Install | PlanAction::Replace { .. } => names
            .iter()
            .find(|(project, _)| *project == entry.project.id)?
            .1
            .clone(),
    };
    Some(InstalledMod {
        project: entry.project.id.clone(),
        slug: entry.project.slug.clone(),
        title: entry.project.title.clone(),
        version: entry.version.id.clone(),
        version_number: entry.version.number.clone(),
        file_name,
        sha512: entry.file.sha512,
        size: entry.file.size,
        reason: entry.reason,
        requires: entry
            .version
            .required_dependencies()
            .filter_map(|dependency| dependency.project.clone())
            .collect(),
        incompatible: entry.version.incompatible_projects().cloned().collect(),
    })
}

fn report(plan: &ModInstallPlan, downloaded_bytes: u64) -> ModInstallReport {
    ModInstallReport {
        mods: plan
            .entries
            .iter()
            .map(|entry| ReportedMod {
                project: entry.project.id.clone(),
                title: entry.project.title.clone(),
                version_number: entry.version.number.clone(),
                was_downloaded: entry.action != PlanAction::Keep,
            })
            .collect(),
        skipped: plan.skipped.clone(),
        downloaded_bytes,
    }
}
