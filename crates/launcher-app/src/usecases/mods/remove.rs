//! Use cases: see what removing mods would break, and remove them.

use std::collections::BTreeMap;

use launcher_domain::instance::InstanceId;
use launcher_domain::mods::{ModFileName, OrphanPolicy, ProjectId, RemovalPlan};

use super::ModsError;
use crate::activity::InstanceActivity;
use crate::ports::{InstanceModsStore, InstanceRepository, ModFiles};

/// What removing some mods would do, with the names to show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemovalPreview {
    /// Who blocks the removal, and which dependencies would be left without a mod that needs
    /// them.
    pub plan: RemovalPlan,
    /// The name of every installed mod, by project.
    pub names: BTreeMap<ProjectId, String>,
}

/// Plans a removal: which of the mods are still needed by others, and which dependencies
/// would be left over. It changes nothing and needs no network.
pub struct PlanModRemoval<R, M> {
    instances: R,
    store: M,
}

impl<R: InstanceRepository, M: InstanceModsStore> PlanModRemoval<R, M> {
    /// The use case over the given ports.
    #[must_use]
    pub fn new(instances: R, store: M) -> Self {
        Self { instances, store }
    }

    /// What removing `projects` from the instance `id` would do.
    ///
    /// # Errors
    /// Returns the reason the instance or its list of mods cannot be read.
    pub fn execute(
        &self,
        id: &InstanceId,
        projects: &[ProjectId],
    ) -> Result<RemovalPreview, ModsError> {
        self.instances.get(id)?;
        let installed = self.store.load(id)?;
        let names = installed
            .all()
            .iter()
            .map(|kept| (kept.project.clone(), kept.title.clone()))
            .collect();
        Ok(RemovalPreview {
            plan: installed.plan_removal(projects),
            names,
        })
    }
}

/// What a removal did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemovalReport {
    /// The projects whose files were deleted.
    pub removed: Vec<ProjectId>,
}

/// Removes mods that Infernales installed. A mod that others still need is not removed
/// unless the player removes those too; jars the player put by hand are never touched.
pub struct RemoveMods<R, M, F> {
    instances: R,
    store: M,
    files: F,
    activity: InstanceActivity,
}

impl<R: InstanceRepository, M: InstanceModsStore, F: ModFiles> RemoveMods<R, M, F> {
    /// The use case over the given ports, reserving the instance in `activity`.
    #[must_use]
    pub fn new(instances: R, store: M, files: F, activity: InstanceActivity) -> Self {
        Self {
            instances,
            store,
            files,
            activity,
        }
    }

    /// Removes `projects` from the instance `id`, and the dependencies nobody needs any more
    /// when `orphans` says so.
    ///
    /// The files go first and the list second, so a failure never leaves a record of a mod
    /// that is not there as if it were installed: at worst a record of a missing file, which
    /// the list shows and a new install repairs.
    ///
    /// # Errors
    /// Returns [`ModsError::Busy`] while the instance installs or plays,
    /// [`ModsError::NothingToRemove`] when none of the projects is installed,
    /// [`ModsError::RemovalBlocked`] with who still needs them, or the reason the files or the
    /// list cannot be changed.
    pub fn execute(
        &self,
        id: &InstanceId,
        projects: &[ProjectId],
        orphans: OrphanPolicy,
    ) -> Result<RemovalReport, ModsError> {
        let _lease = self.activity.start_maintenance(id)?;
        self.instances.get(id)?;
        let installed = self.store.load(id)?;
        let plan = installed.plan_removal(projects);
        if plan.requested.is_empty() {
            return Err(ModsError::NothingToRemove);
        }
        if !plan.is_allowed() {
            return Err(ModsError::RemovalBlocked(plan.blocked));
        }
        let removed = plan.projects_to_remove(orphans);
        let names: Vec<ModFileName> = installed
            .all()
            .iter()
            .filter(|kept| removed.contains(&kept.project))
            .map(|kept| kept.file_name.clone())
            .collect();
        self.files.remove(id, &names)?;
        self.store.save(id, &installed.without(&removed))?;
        Ok(RemovalReport { removed })
    }
}
