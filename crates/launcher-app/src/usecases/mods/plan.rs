//! Use case: plan what a request would install, replace or leave out, without changing
//! anything. It is what the "to install" tray shows before the player confirms.

use launcher_domain::instance::{Instance, InstanceId};
use launcher_domain::mods::{
    InstallReason, InstalledMods, ModInstallPlan, ModTarget, ProjectId, Resolution, SkipReason,
};

use super::ModsError;
use super::icons::IconAddresses;
use super::resolve::{ModResolver, Root};
use crate::cancellation::CancellationToken;
use crate::ports::{InstanceModsStore, InstanceRepository, ModFiles, ModSource, RecipeCatalog};

/// Most projects one request names, so a request stays a handful of mods.
pub const MAX_REQUESTED_MODS: usize = 16;

/// Which installed mods an update looks at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateScope {
    /// Every mod Infernales installed in the instance.
    All,
    /// Only these ones.
    Projects(Vec<ProjectId>),
}

/// What the player wants. It only names things: the addresses and hashes of the files are
/// resolved again from the mod source whenever a request is planned or carried out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModRequest {
    /// These projects, chosen by the player.
    Projects(Vec<ProjectId>),
    /// Every mod of the recipe with this identifier.
    Recipe(String),
    /// The newest compatible version of installed mods.
    Updates(UpdateScope),
}

/// The ports planning and installing mods need.
pub struct ModPorts<R, S, M, F, C> {
    /// Where instances are kept.
    pub instances: R,
    /// Where mods come from.
    pub source: S,
    /// What Infernales installed in each instance.
    pub store: M,
    /// The `mods` folder of each instance.
    pub files: F,
    /// The recipes that ship with the launcher.
    pub recipes: C,
}

/// Plans a [`ModRequest`] for an instance.
pub struct PlanMods<R, S, M, F, C> {
    pub(super) ports: ModPorts<R, S, M, F, C>,
    pub(super) icons: IconAddresses,
}

impl<R, S, M, F, C> PlanMods<R, S, M, F, C>
where
    R: InstanceRepository,
    S: ModSource,
    M: InstanceModsStore,
    F: ModFiles,
    C: RecipeCatalog,
{
    /// The use case over the given ports. Icon addresses it sees are remembered in `icons`.
    #[must_use]
    pub fn new(ports: ModPorts<R, S, M, F, C>, icons: IconAddresses) -> Self {
        Self { ports, icons }
    }

    /// What `request` would do in the instance `id`: the mods to install with their
    /// dependencies and why, those that are replaced or kept, and those left out.
    ///
    /// # Errors
    /// Returns [`ModsError::NoLoader`] for an instance without a mod loader, the reason the
    /// instance or its list of mods cannot be read, [`ModsError::UnknownRecipe`], or the
    /// failure of the mod source.
    pub async fn execute(
        &self,
        id: &InstanceId,
        request: &ModRequest,
        cancel: &CancellationToken,
    ) -> Result<ModInstallPlan, ModsError> {
        let instance = self.ports.instances.get(id)?;
        let target = target_of(&instance)?;
        let installed = self.present_mods(id)?;
        let roots = self.roots_of(request, &installed)?;
        let resolver = ModResolver {
            source: &self.ports.source,
        };
        let start = Resolution::new(target, installed.clone());
        let mut plan = resolver.resolve(start, &roots, cancel).await?;
        if matches!(request, ModRequest::Updates(_)) {
            // An installed mod with nothing newer is simply up to date, not "left out".
            plan.skipped.retain(|skipped| {
                let is_unavailable = matches!(
                    skipped.reason,
                    SkipReason::NoCompatibleVersion | SkipReason::NotFound
                );
                !(is_unavailable && installed.get(&skipped.project).is_some())
            });
        }
        for entry in &plan.entries {
            self.icons.remember(&entry.project);
        }
        Ok(plan)
    }

    /// The mods Infernales installed whose file is still in the mods folder. A record whose
    /// file is gone counts as not installed, so installing it again repairs it.
    fn present_mods(&self, id: &InstanceId) -> Result<InstalledMods, ModsError> {
        let installed = self.ports.store.load(id)?;
        let jars = self.ports.files.list(id)?;
        let missing: Vec<ProjectId> = installed
            .all()
            .iter()
            .filter(|kept| {
                !jars
                    .iter()
                    .any(|jar| jar.name.eq_ignore_ascii_case(kept.file_name.as_str()))
            })
            .map(|kept| kept.project.clone())
            .collect();
        Ok(installed.without(&missing))
    }

    fn roots_of(
        &self,
        request: &ModRequest,
        installed: &InstalledMods,
    ) -> Result<Vec<Root>, ModsError> {
        match request {
            ModRequest::Projects(projects) => {
                if projects.len() > MAX_REQUESTED_MODS {
                    return Err(ModsError::TooManyRequested {
                        max: MAX_REQUESTED_MODS,
                    });
                }
                Ok(chosen(projects))
            }
            ModRequest::Recipe(id) => {
                let recipe = self
                    .ports
                    .recipes
                    .recipes()
                    .iter()
                    .find(|recipe| recipe.id() == id)
                    .ok_or_else(|| ModsError::UnknownRecipe(id.clone()))?;
                let slugs: Vec<ProjectId> = recipe
                    .mods()
                    .iter()
                    .map(|entry| entry.slug.clone())
                    .collect();
                Ok(chosen(&slugs))
            }
            ModRequest::Updates(scope) => Ok(installed
                .all()
                .iter()
                .filter(|kept| match scope {
                    UpdateScope::All => true,
                    UpdateScope::Projects(projects) => {
                        projects.iter().any(|name| kept.is_named(name))
                    }
                })
                .map(|kept| Root {
                    project: kept.project.clone(),
                    reason: kept.reason,
                })
                .collect()),
        }
    }
}

/// The target of an instance: its Minecraft version and loader.
pub(super) fn target_of(instance: &Instance) -> Result<ModTarget, ModsError> {
    ModTarget::new(instance.version.clone(), instance.loader.kind()).ok_or(ModsError::NoLoader)
}

fn chosen(projects: &[ProjectId]) -> Vec<Root> {
    let mut roots: Vec<Root> = Vec::new();
    for project in projects {
        if !roots.iter().any(|root| &root.project == project) {
            roots.push(Root {
                project: project.clone(),
                reason: InstallReason::Chosen,
            });
        }
    }
    roots
}
