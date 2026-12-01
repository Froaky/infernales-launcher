//! Resolving the mods of a request into a plan, asking the mod source for what is missing.

use launcher_domain::mods::{
    DependencyNeed, InstallReason, ModInstallPlan, ModProject, ModTarget, ModVersion, ProjectId,
    Resolution, SkipReason, select_version,
};

use super::ModsError;
use crate::cancellation::CancellationToken;
use crate::ports::{ModSource, ModSourceError};

/// A project to put in the plan and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Root {
    pub project: ProjectId,
    pub reason: InstallReason,
}

/// A project fetched from the source that was asked for, and why.
#[derive(Clone, Copy)]
struct Candidate<'a> {
    project: &'a ModProject,
    reason: InstallReason,
}

/// Drives the domain's [`Resolution`] with the answers of a [`ModSource`].
///
/// Each root is resolved on a copy of the state, so one that cannot be installed leaves
/// nothing behind and does not stop the others. A failure of the source, instead, stops
/// everything: a plan built on half of the answers would be wrong.
pub(super) struct ModResolver<'a, S> {
    pub source: &'a S,
}

impl<S: ModSource> ModResolver<'_, S> {
    pub async fn resolve(
        &self,
        start: Resolution,
        roots: &[Root],
        cancel: &CancellationToken,
    ) -> Result<ModInstallPlan, ModsError> {
        let ids: Vec<ProjectId> = roots.iter().map(|root| root.project.clone()).collect();
        let projects = if ids.is_empty() {
            Vec::new()
        } else {
            self.source.projects(&ids).await?
        };
        let mut resolution = start;
        for root in roots {
            if cancel.is_cancelled() {
                return Err(ModsError::Cancelled);
            }
            let Some(project) = find(&projects, &root.project) else {
                resolution.skip(root.project.clone(), None, SkipReason::NotFound);
                continue;
            };
            let mut trial = resolution.clone();
            let candidate = Candidate {
                project,
                reason: root.reason,
            };
            match self.resolve_root(&mut trial, &candidate, cancel).await? {
                None => resolution = trial,
                Some(reason) => {
                    resolution.skip(project.id.clone(), Some(project.title.clone()), reason);
                }
            }
        }
        Ok(resolution.into_plan())
    }

    /// Adds `project` and everything it needs to `resolution`. `None` when it all fits, or the
    /// reason the project cannot be installed.
    async fn resolve_root(
        &self,
        resolution: &mut Resolution,
        candidate: &Candidate<'_>,
        cancel: &CancellationToken,
    ) -> Result<Option<SkipReason>, ModsError> {
        let Candidate { project, reason } = *candidate;
        let target = resolution.target().clone();
        let versions = self.source.project_versions(&project.id, &target).await?;
        let Some(best) = select_version(&versions, &target) else {
            return Ok(Some(SkipReason::NoCompatibleVersion));
        };
        if let Err(reason) = resolution.add_root(project.clone(), best.clone(), reason) {
            return Ok(Some(reason));
        }
        while let Some(need) = resolution.next_need() {
            if cancel.is_cancelled() {
                return Err(ModsError::Cancelled);
            }
            let Some((found, versions)) = self.fetch_need(&need, &target).await? else {
                return Ok(Some(SkipReason::MissingDependency {
                    dependency: describe(&need),
                }));
            };
            if let Err(reason) = resolution.supply(&need, found, &versions) {
                return Ok(Some(reason));
            }
        }
        Ok(None)
    }

    /// The project a dependency names and its versions for the target. `None` when the
    /// source does not have it.
    async fn fetch_need(
        &self,
        need: &DependencyNeed,
        target: &ModTarget,
    ) -> Result<Option<(ModProject, Vec<ModVersion>)>, ModsError> {
        let project = match (&need.project, &need.version) {
            (Some(project), _) => project.clone(),
            (None, Some(version)) => {
                let found = self.source.versions(std::slice::from_ref(version)).await?;
                match found.first() {
                    Some(version) => version.project.clone(),
                    None => return Ok(None),
                }
            }
            (None, None) => return Ok(None),
        };
        let found = match self.source.project(&project).await {
            Ok(found) => found,
            Err(ModSourceError::NotFound) => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        let versions = self.source.project_versions(&found.id, target).await?;
        Ok(Some((found, versions)))
    }
}

fn find<'a>(projects: &'a [ModProject], wanted: &ProjectId) -> Option<&'a ModProject> {
    projects
        .iter()
        .find(|project| project.id == *wanted || project.slug == wanted.as_str())
}

fn describe(need: &DependencyNeed) -> String {
    need.project
        .as_ref()
        .map(ToString::to_string)
        .or_else(|| need.version.as_ref().map(ToString::to_string))
        .unwrap_or_default()
}
