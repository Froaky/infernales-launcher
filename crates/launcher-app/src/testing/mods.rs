//! Fakes for the mods of an instance: the list on disk, the `mods` folder, icons and recipes.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use launcher_domain::install::layout;
use launcher_domain::instance::InstanceId;
use launcher_domain::mods::icon::ImageKind;
use launcher_domain::mods::recipe::Recipe;
use launcher_domain::mods::{InstalledMods, ListedJar, ModFileName, ProjectId};
use launcher_domain::relative_path::RelativePath;

use crate::ports::{
    IconError, IconImage, InstanceModsStore, ModFiles, ModIcons, ModsStoreError, RecipeCatalog,
    Sha1Hasher, StagedMod, StorageError,
};

use super::InMemoryDisk;

/// How a planted list of mods is damaged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModsDamage {
    /// Not in the expected format.
    Corrupt,
    /// Written by a newer launcher.
    Newer,
}

/// An in-memory `mods.json` per instance.
#[derive(Debug, Default)]
pub struct InMemoryModsStore {
    lists: Mutex<HashMap<InstanceId, Result<InstalledMods, ModsStoreError>>>,
}

impl InMemoryModsStore {
    /// A store where no instance has mods.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Makes the list of `instance` unreadable.
    pub fn plant(&self, instance: &InstanceId, damage: ModsDamage) {
        let error = match damage {
            ModsDamage::Corrupt => ModsStoreError::Corrupt,
            ModsDamage::Newer => ModsStoreError::UnsupportedSchema { version: 99 },
        };
        self.lock().insert(instance.clone(), Err(error));
    }

    fn lock(
        &self,
    ) -> std::sync::MutexGuard<'_, HashMap<InstanceId, Result<InstalledMods, ModsStoreError>>> {
        self.lists.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl InstanceModsStore for InMemoryModsStore {
    fn load(&self, instance: &InstanceId) -> Result<InstalledMods, ModsStoreError> {
        self.lock()
            .get(instance)
            .cloned()
            .unwrap_or_else(|| Ok(InstalledMods::default()))
    }

    fn save(&self, instance: &InstanceId, mods: &InstalledMods) -> Result<(), ModsStoreError> {
        if let Some(Err(error)) = self.lock().get(instance) {
            return Err(*error);
        }
        self.lock().insert(instance.clone(), Ok(mods.clone()));
        Ok(())
    }

    fn copy(&self, from: &InstanceId, to: &InstanceId) -> Result<(), ModsStoreError> {
        let copied = self.lock().get(from).cloned();
        match copied {
            Some(Ok(list)) => self.save(to, &list),
            Some(Err(error)) => Err(error),
            None => Ok(()),
        }
    }
}

/// The `mods` folder and the staging folder of every instance, in an [`InMemoryDisk`] (the one
/// the fake downloader writes to, so a staged download can be moved).
#[derive(Debug, Clone)]
pub struct InMemoryModFiles<H> {
    disk: InMemoryDisk<H>,
    publish_failure: std::sync::Arc<Mutex<Option<ModFileName>>>,
}

impl<H: Sha1Hasher + Send + Sync> InMemoryModFiles<H> {
    /// The folders of `disk`.
    #[must_use]
    pub fn new(disk: InMemoryDisk<H>) -> Self {
        Self {
            disk,
            publish_failure: std::sync::Arc::default(),
        }
    }

    /// Makes [`ModFiles::publish`] fail when it reaches the file called `name`.
    pub fn fail_publishing(&self, name: &ModFileName) {
        *self
            .publish_failure
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(name.clone());
    }

    /// Puts a jar in the `mods` folder of `instance`, as a player would by hand.
    pub fn put_jar(&self, instance: &InstanceId, name: &str, content: &[u8]) {
        if let Ok(path) = mods_path(instance, name) {
            self.disk.write(&path, content);
        }
    }

    /// The names of the files in the `mods` folder of `instance`, sorted.
    #[must_use]
    pub fn jars(&self, instance: &InstanceId) -> Vec<String> {
        let mut names: Vec<String> = self
            .list(instance)
            .unwrap_or_default()
            .into_iter()
            .map(|jar| jar.name)
            .collect();
        names.sort();
        names
    }

    /// The content of a jar of `instance`.
    #[must_use]
    pub fn content(&self, instance: &InstanceId, name: &str) -> Option<Vec<u8>> {
        mods_path(instance, name)
            .ok()
            .and_then(|path| self.disk.read(&path))
    }

    /// Every path under the staging folder of `instance`.
    #[must_use]
    pub fn staged(&self, instance: &InstanceId) -> Vec<String> {
        let prefix = layout::instance_mods_staging(instance.as_str())
            .map(|folder| format!("{folder}/"))
            .unwrap_or_default();
        self.disk
            .paths()
            .into_iter()
            .filter(|path| path.starts_with(&prefix))
            .collect()
    }
}

fn mods_path(instance: &InstanceId, name: &str) -> Result<RelativePath, StorageError> {
    let folder = layout::instance_mods(instance.as_str()).map_err(|_| StorageError)?;
    RelativePath::parse_segment(name)
        .map(|name| folder.join(&name))
        .map_err(|_| StorageError)
}

impl<H: Sha1Hasher + Send + Sync> ModFiles for InMemoryModFiles<H> {
    fn list(&self, instance: &InstanceId) -> Result<Vec<ListedJar>, StorageError> {
        let folder = layout::instance_mods(instance.as_str()).map_err(|_| StorageError)?;
        let prefix = format!("{folder}/");
        let mut jars = Vec::new();
        for path in self.disk.paths() {
            let Some(name) = path
                .strip_prefix(&prefix)
                .filter(|name| !name.contains('/'))
            else {
                continue;
            };
            let size = RelativePath::parse(&path)
                .ok()
                .and_then(|path| self.disk.read(&path))
                .map_or(0, |content| content.len() as u64);
            jars.push(ListedJar {
                name: name.to_owned(),
                size,
            });
        }
        Ok(jars)
    }

    fn publish(&self, instance: &InstanceId, files: &[StagedMod]) -> Result<(), StorageError> {
        let failing = self
            .publish_failure
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let mut moved: Vec<(RelativePath, Option<Vec<u8>>)> = Vec::new();
        for file in files {
            let target = mods_path(instance, file.name.as_str())?;
            let content = self.disk.read(&file.staged);
            let broken = failing.as_ref() == Some(&file.name) || content.is_none();
            if broken {
                for (path, previous) in moved {
                    match previous {
                        Some(content) => self.disk.write(&path, &content),
                        None => self.disk.remove(&path),
                    }
                }
                return Err(StorageError);
            }
            moved.push((target.clone(), self.disk.read(&target)));
            self.disk.write(&target, &content.unwrap_or_default());
            self.disk.remove(&file.staged);
        }
        Ok(())
    }

    fn remove(&self, instance: &InstanceId, names: &[ModFileName]) -> Result<(), StorageError> {
        for name in names {
            self.disk.remove(&mods_path(instance, name.as_str())?);
        }
        Ok(())
    }

    fn clear_staging(&self, instance: &InstanceId) -> Result<(), StorageError> {
        for path in self.staged(instance) {
            if let Ok(path) = RelativePath::parse(&path) {
                self.disk.remove(&path);
            }
        }
        Ok(())
    }
}

/// Recipes held in memory.
#[derive(Debug, Clone, Default)]
pub struct InMemoryRecipes(Vec<Recipe>);

impl InMemoryRecipes {
    /// These recipes, in this order.
    #[must_use]
    pub fn new(recipes: Vec<Recipe>) -> Self {
        Self(recipes)
    }
}

impl RecipeCatalog for InMemoryRecipes {
    fn recipes(&self) -> &[Recipe] {
        &self.0
    }
}

/// Icons held in memory: a download serves the image planted for the project and counts.
#[derive(Debug, Default)]
pub struct InMemoryModIcons {
    cached: Mutex<HashMap<ProjectId, IconImage>>,
    served: Mutex<HashMap<ProjectId, Result<IconImage, IconError>>>,
    fetches: Mutex<Vec<String>>,
}

impl InMemoryModIcons {
    /// No icon cached and none served.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Makes a download for `project` return `answer`.
    #[must_use]
    pub fn serving(self, project: &ProjectId, answer: Result<IconImage, IconError>) -> Self {
        self.served
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(project.clone(), answer);
        self
    }

    /// The addresses downloaded so far, in order.
    #[must_use]
    pub fn fetches(&self) -> Vec<String> {
        self.fetches
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// A tiny PNG-looking image, for tests that only need some image.
    #[must_use]
    pub fn sample_image() -> IconImage {
        IconImage {
            kind: ImageKind::Png,
            bytes: b"\x89PNG\r\n\x1a\nfake".to_vec(),
        }
    }
}

impl ModIcons for InMemoryModIcons {
    fn cached(&self, project: &ProjectId) -> Result<Option<IconImage>, IconError> {
        Ok(self
            .cached
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(project)
            .cloned())
    }

    fn fetch(
        &self,
        project: &ProjectId,
        url: &str,
    ) -> impl Future<Output = Result<IconImage, IconError>> + Send {
        self.fetches
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(url.to_owned());
        let answer = self
            .served
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(project)
            .cloned()
            .unwrap_or(Err(IconError::Unreachable));
        if let Ok(image) = &answer {
            self.cached
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .insert(project.clone(), image.clone());
        }
        std::future::ready(answer)
    }
}
