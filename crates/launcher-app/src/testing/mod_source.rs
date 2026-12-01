//! Fake [`ModSource`] that answers from memory.

use std::sync::{Mutex, PoisonError};

use launcher_domain::mods::search::{ModSearch, ModSearchPage};
use launcher_domain::mods::{ModProject, ModTarget, ModVersion, ModVersionId, ProjectId};

use crate::ports::{ModSource, ModSourceError};

/// A [`ModSource`] with a fixed set of projects and versions. Every call is recorded, so tests
/// can check what was asked, and that nothing was asked when nothing had to be.
#[derive(Debug, Default)]
pub struct InMemoryModSource {
    projects: Vec<ModProject>,
    versions: Vec<ModVersion>,
    failure: Option<ModSourceError>,
    calls: Mutex<Vec<String>>,
}

impl InMemoryModSource {
    /// A source with nothing in it.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a project with its versions.
    #[must_use]
    pub fn with_project(mut self, project: ModProject, versions: Vec<ModVersion>) -> Self {
        self.projects.push(project);
        self.versions.extend(versions);
        self
    }

    /// A source whose every call fails with `error`.
    #[must_use]
    pub fn failing(error: ModSourceError) -> Self {
        Self {
            failure: Some(error),
            ..Self::default()
        }
    }

    /// The calls made so far, as `name:argument`, in order.
    #[must_use]
    pub fn calls(&self) -> Vec<String> {
        self.calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn record(&self, call: String) -> Result<(), ModSourceError> {
        self.calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(call);
        self.failure.clone().map_or(Ok(()), Err)
    }

    /// A project by id or slug.
    fn find(&self, id: &ProjectId) -> Option<&ModProject> {
        self.projects
            .iter()
            .find(|project| project.id == *id || project.slug == id.as_str())
    }

    fn versions_of(&self, project: &ModProject, target: &ModTarget) -> Vec<ModVersion> {
        self.versions
            .iter()
            .filter(|version| version.project == project.id && version.is_compatible(target))
            .cloned()
            .collect()
    }

    fn matches(project: &ModProject, text: &str) -> bool {
        let words = text.to_lowercase();
        words.split_whitespace().all(|word| {
            [&project.title, &project.slug, &project.description]
                .iter()
                .any(|field| field.to_lowercase().contains(word))
        })
    }
}

impl ModSource for InMemoryModSource {
    fn search(
        &self,
        search: &ModSearch,
    ) -> impl Future<Output = Result<ModSearchPage, ModSourceError>> + Send {
        let answer = self.record(format!("search:{}", search.text)).map(|()| {
            let matching: Vec<&ModProject> = self
                .projects
                .iter()
                .filter(|project| Self::matches(project, &search.text))
                .filter(|project| !self.versions_of(project, &search.target).is_empty())
                .collect();
            let hits = matching
                .iter()
                .skip(search.offset as usize)
                .take(search.limit as usize)
                .map(|project| (*project).clone())
                .collect();
            ModSearchPage {
                hits,
                total: matching.len() as u64,
                offset: search.offset,
            }
        });
        std::future::ready(answer)
    }

    fn project(
        &self,
        id: &ProjectId,
    ) -> impl Future<Output = Result<ModProject, ModSourceError>> + Send {
        let answer = self
            .record(format!("project:{id}"))
            .and_then(|()| self.find(id).cloned().ok_or(ModSourceError::NotFound));
        std::future::ready(answer)
    }

    fn projects(
        &self,
        ids: &[ProjectId],
    ) -> impl Future<Output = Result<Vec<ModProject>, ModSourceError>> + Send {
        let names: Vec<&str> = ids.iter().map(ProjectId::as_str).collect();
        let answer = self
            .record(format!("projects:{}", names.join(",")))
            .map(|()| ids.iter().filter_map(|id| self.find(id).cloned()).collect());
        std::future::ready(answer)
    }

    fn project_versions(
        &self,
        project: &ProjectId,
        target: &ModTarget,
    ) -> impl Future<Output = Result<Vec<ModVersion>, ModSourceError>> + Send {
        let answer = self
            .record(format!("versions-of:{project}"))
            .and_then(|()| {
                let found = self.find(project).ok_or(ModSourceError::NotFound)?;
                Ok(self.versions_of(found, target))
            });
        std::future::ready(answer)
    }

    fn versions(
        &self,
        ids: &[ModVersionId],
    ) -> impl Future<Output = Result<Vec<ModVersion>, ModSourceError>> + Send {
        let names: Vec<&str> = ids.iter().map(ModVersionId::as_str).collect();
        let answer = self
            .record(format!("versions:{}", names.join(",")))
            .map(|()| {
                self.versions
                    .iter()
                    .filter(|version| ids.contains(&version.id))
                    .cloned()
                    .collect()
            });
        std::future::ready(answer)
    }
}
