//! The plan of an installation: which mods, which versions, why each one, and what was left
//! out. Built by resolving the required dependencies of the mods the player chose.
//!
//! Resolution is a small state machine the use case drives, because fetching is `async` and
//! this crate is not: the use case adds a chosen mod ([`Resolution::add_root`]), then answers
//! each dependency that is still missing ([`Resolution::next_need`] and
//! [`Resolution::supply`]) until none is left. Every chosen mod is resolved on a **copy** of
//! the state; if it fails (no compatible version of something it needs, a conflict, a limit)
//! the copy is dropped and the mod is reported as skipped, so a failing mod never leaves its
//! dependencies behind and never stops the rest of a recipe.

use std::collections::VecDeque;

use super::ids::{ModVersionId, ProjectId};
use super::installed::{InstallReason, InstalledMods};
use super::project::{ModFile, ModProject, ModTarget, ModVersion, select_version};

/// Longest chain of dependencies followed from a chosen mod (a needs b needs c… counts 1, 2…).
pub const MAX_DEPENDENCY_DEPTH: usize = 6;
/// Most mods in one plan, the ones the player chose and the ones they drag in.
pub const MAX_PLAN_MODS: usize = 48;
/// Largest file accepted. The biggest popular mods are around 50 MB.
pub const MAX_FILE_BYTES: u64 = 128 * 1024 * 1024;
/// Most bytes one plan downloads.
pub const MAX_PLAN_BYTES: u64 = 512 * 1024 * 1024;

/// What the plan does with one mod.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanAction {
    /// Download and add it.
    Install,
    /// Download this version and remove the one that was installed.
    Replace {
        /// The version that is replaced.
        replaces: ModVersionId,
    },
    /// It is already installed with this very version: nothing to download.
    Keep,
}

/// One mod of the plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanEntry {
    /// The project.
    pub project: ModProject,
    /// The version to install.
    pub version: ModVersion,
    /// The file of that version to download.
    pub file: ModFile,
    /// Why it is in the plan: chosen by the player, or needed by another mod.
    pub reason: InstallReason,
    /// The mods of the plan that need it.
    pub required_by: Vec<ProjectId>,
    /// What happens to it.
    pub action: PlanAction,
}

/// Why a mod the player asked for is not in the plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SkipReason {
    /// The source has no such project.
    NotFound,
    /// It has no version for the Minecraft version and loader of the instance.
    NoCompatibleVersion,
    /// A mod it cannot work without has no version for the instance.
    MissingDependency {
        /// The name of the missing mod, or its identifier when the name is unknown.
        dependency: String,
    },
    /// It refuses to work with a mod that is installed or in the plan, or that mod refuses it.
    Conflict {
        /// The name of the other mod.
        with: String,
    },
    /// Its file is larger than the limit, or the plan would download too much.
    TooLarge,
    /// The plan would have too many mods, or too long a chain of dependencies.
    LimitExceeded,
}

/// A mod left out of the plan, with the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkippedMod {
    /// The project that was asked for.
    pub project: ProjectId,
    /// Its name, when it is known.
    pub title: Option<String>,
    /// Why it is not installed.
    pub reason: SkipReason,
}

/// A dependency that is not satisfied yet: the use case must find a version of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DependencyNeed {
    /// The project, when the dependency names it; otherwise only [`DependencyNeed::version`]
    /// is known and the use case asks the source which project it belongs to.
    pub project: Option<ProjectId>,
    /// The version the author tested with, when pinned.
    pub version: Option<ModVersionId>,
    /// The mod that needs it.
    pub required_by: ProjectId,
    depth: usize,
}

/// A mod about to join the plan, and how it got there.
struct Addition {
    project: ModProject,
    version: ModVersion,
    reason: InstallReason,
    required_by: Option<ProjectId>,
    depth: usize,
}

/// A resolution in progress. Cheap to copy, so a failed attempt is simply dropped.
#[derive(Debug, Clone)]
pub struct Resolution {
    target: ModTarget,
    installed: InstalledMods,
    entries: Vec<PlanEntry>,
    skipped: Vec<SkippedMod>,
    needs: VecDeque<DependencyNeed>,
}

impl Resolution {
    /// A resolution for `target`, over the mods already `installed`.
    #[must_use]
    pub fn new(target: ModTarget, installed: InstalledMods) -> Self {
        Self {
            target,
            installed,
            entries: Vec::new(),
            skipped: Vec::new(),
            needs: VecDeque::new(),
        }
    }

    /// What the mods have to work with.
    #[must_use]
    pub fn target(&self) -> &ModTarget {
        &self.target
    }

    /// Adds a mod that was asked for (by the player, or an update of one that is installed),
    /// and queues what it needs.
    ///
    /// # Errors
    /// Returns why the mod cannot be part of the plan. Nothing is changed in that case.
    pub fn add_root(
        &mut self,
        project: ModProject,
        version: ModVersion,
        reason: InstallReason,
    ) -> Result<(), SkipReason> {
        let addition = Addition {
            project,
            version,
            reason,
            required_by: None,
            depth: 0,
        };
        self.add(addition)
    }

    /// The next dependency to find, skipping the ones that are already satisfied.
    pub fn next_need(&mut self) -> Option<DependencyNeed> {
        while let Some(need) = self.needs.pop_front() {
            let satisfied = need.project.as_ref().is_some_and(|project| {
                self.note_required_by(project, &need.required_by) || self.is_installed(project)
            });
            if !satisfied {
                return Some(need);
            }
        }
        None
    }

    /// Answers `need` with the project and its versions for the target (the pinned one
    /// included, if there is one). Installs the pinned version when it works with the target,
    /// and the best version otherwise.
    ///
    /// # Errors
    /// Returns why the dependency cannot be part of the plan; the caller drops this copy of
    /// the resolution and skips the mod that needed it.
    pub fn supply(
        &mut self,
        need: &DependencyNeed,
        project: ModProject,
        candidates: &[ModVersion],
    ) -> Result<(), SkipReason> {
        if self.note_required_by(&project.id, &need.required_by) || self.is_installed(&project.id) {
            return Ok(());
        }
        if need.depth > MAX_DEPENDENCY_DEPTH {
            return Err(SkipReason::LimitExceeded);
        }
        let pinned = need.version.as_ref().and_then(|wanted| {
            candidates.iter().find(|candidate| {
                &candidate.id == wanted
                    && candidate.is_compatible(&self.target)
                    && candidate.installable_file().is_some()
            })
        });
        let Some(version) = pinned.or_else(|| select_version(candidates, &self.target)) else {
            return Err(SkipReason::MissingDependency {
                dependency: project.title,
            });
        };
        let addition = Addition {
            version: version.clone(),
            project,
            reason: InstallReason::Dependency,
            required_by: Some(need.required_by.clone()),
            depth: need.depth,
        };
        self.add(addition)
    }

    /// Records that a mod that was asked for is left out, and why.
    pub fn skip(&mut self, project: ProjectId, title: Option<String>, reason: SkipReason) {
        self.skipped.push(SkippedMod {
            project,
            title,
            reason,
        });
    }

    /// The plan.
    #[must_use]
    pub fn into_plan(self) -> ModInstallPlan {
        ModInstallPlan {
            target: self.target,
            entries: self.entries,
            skipped: self.skipped,
        }
    }

    fn add(&mut self, addition: Addition) -> Result<(), SkipReason> {
        let Addition {
            project,
            version,
            reason,
            required_by,
            depth,
        } = addition;
        let file = self.accept(&version)?;
        if let Some(entry) = self
            .entries
            .iter_mut()
            .find(|entry| entry.project.id == project.id)
        {
            // Asked for twice: the player's choice wins over "needed by another mod".
            if reason == InstallReason::Chosen {
                entry.reason = InstallReason::Chosen;
            }
            return Ok(());
        }
        self.check_conflicts(&project, &version)?;
        self.check_limits(&file)?;
        let (action, reason) = self.action_for(&project.id, &version, reason);
        self.queue_needs(&project.id, &version, depth);
        self.entries.push(PlanEntry {
            required_by: required_by.into_iter().collect(),
            project,
            version,
            file,
            reason,
            action,
        });
        Ok(())
    }

    /// What to do with `version` given what is installed, and the reason it is kept with: a
    /// mod the player chose before stays chosen.
    fn action_for(
        &self,
        project: &ProjectId,
        version: &ModVersion,
        reason: InstallReason,
    ) -> (PlanAction, InstallReason) {
        let Some(current) = self.installed.get(project) else {
            return (PlanAction::Install, reason);
        };
        let action = if current.version == version.id {
            PlanAction::Keep
        } else {
            PlanAction::Replace {
                replaces: current.version.clone(),
            }
        };
        let reason = if current.reason == InstallReason::Chosen {
            InstallReason::Chosen
        } else {
            reason
        };
        (action, reason)
    }

    /// The file to download, if the version can be installed here at all.
    fn accept(&self, version: &ModVersion) -> Result<ModFile, SkipReason> {
        if !version.is_compatible(&self.target) {
            return Err(SkipReason::NoCompatibleVersion);
        }
        let file = version
            .installable_file()
            .ok_or(SkipReason::NoCompatibleVersion)?;
        if file.size > MAX_FILE_BYTES {
            return Err(SkipReason::TooLarge);
        }
        Ok(file.clone())
    }

    fn check_limits(&self, file: &ModFile) -> Result<(), SkipReason> {
        if self.entries.len() >= MAX_PLAN_MODS {
            return Err(SkipReason::LimitExceeded);
        }
        let total = self
            .entries
            .iter()
            .map(|entry| entry.file.size)
            .sum::<u64>();
        if total.saturating_add(file.size) > MAX_PLAN_BYTES {
            return Err(SkipReason::TooLarge);
        }
        Ok(())
    }

    /// A mod that refuses another one, or is refused by it, cannot join: the player is told,
    /// and nothing is installed in silence.
    fn check_conflicts(
        &self,
        project: &ModProject,
        version: &ModVersion,
    ) -> Result<(), SkipReason> {
        let conflict = |with: &str| SkipReason::Conflict {
            with: with.to_owned(),
        };
        for refused in version
            .incompatible_projects()
            .filter(|other| **other != project.id)
        {
            if let Some(title) = self.title_in_place(refused) {
                return Err(conflict(&title));
            }
        }
        for entry in self
            .entries
            .iter()
            .filter(|entry| entry.project.id != project.id)
        {
            if entry
                .version
                .incompatible_projects()
                .any(|other| *other == project.id)
            {
                return Err(conflict(&entry.project.title));
            }
        }
        let replaced =
            |other: &ProjectId| self.entries.iter().any(|entry| &entry.project.id == other);
        for kept in self
            .installed
            .all()
            .iter()
            .filter(|kept| kept.project != project.id)
        {
            if !replaced(&kept.project) && kept.incompatible.contains(&project.id) {
                return Err(conflict(&kept.title));
            }
        }
        Ok(())
    }

    /// The name of `project` when it is in the plan or installed.
    fn title_in_place(&self, project: &ProjectId) -> Option<String> {
        let planned = self
            .entries
            .iter()
            .find(|entry| &entry.project.id == project)
            .map(|entry| entry.project.title.clone());
        planned.or_else(|| self.installed.get(project).map(|kept| kept.title.clone()))
    }

    fn queue_needs(&mut self, project: &ProjectId, version: &ModVersion, depth: usize) {
        for dependency in version.required_dependencies() {
            self.needs.push_back(DependencyNeed {
                project: dependency.project.clone(),
                version: dependency.version.clone(),
                required_by: project.clone(),
                depth: depth + 1,
            });
        }
    }

    /// Adds `by` to the mods that need `project`, when `project` is in the plan.
    fn note_required_by(&mut self, project: &ProjectId, by: &ProjectId) -> bool {
        let Some(entry) = self
            .entries
            .iter_mut()
            .find(|entry| &entry.project.id == project)
        else {
            return false;
        };
        if !entry.required_by.contains(by) && entry.project.id != *by {
            entry.required_by.push(by.clone());
        }
        true
    }

    fn is_installed(&self, project: &ProjectId) -> bool {
        self.installed.get(project).is_some()
    }
}

/// The plan of an installation: what the player sees in the "to install" tray before
/// confirming, and what the install step later re-derives and carries out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModInstallPlan {
    /// What the mods have to work with.
    pub target: ModTarget,
    /// The mods, in the order they were resolved: each chosen mod followed by what it needs.
    pub entries: Vec<PlanEntry>,
    /// The mods that were asked for and are left out, with the reason.
    pub skipped: Vec<SkippedMod>,
}

impl ModInstallPlan {
    /// The entries that download a file.
    pub fn downloads(&self) -> impl Iterator<Item = &PlanEntry> {
        self.entries
            .iter()
            .filter(|entry| entry.action != PlanAction::Keep)
    }

    /// Bytes the plan downloads.
    #[must_use]
    pub fn download_bytes(&self) -> u64 {
        self.downloads().map(|entry| entry.file.size).sum()
    }

    /// Whether anything would be installed or replaced.
    #[must_use]
    pub fn has_downloads(&self) -> bool {
        self.downloads().next().is_some()
    }
}

#[cfg(test)]
#[path = "plan_tests.rs"]
mod tests;
