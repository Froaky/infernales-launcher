//! Use case: bring the icon of a mod to the interface as a `data:` image.
//!
//! The interface cannot reach any server (its content policy allows only its own files and
//! `data:` images), so it asks for an icon by project and the core downloads it from the mod
//! source's CDN, once, with a size limit and a check that it really is an image.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use launcher_domain::mods::icon::data_url;
use launcher_domain::mods::{ModProject, ProjectId};

use super::ModsError;
use crate::ports::{ModIcons, ModSource, ModSourceError};

/// The most icon addresses kept in memory.
const MAX_REMEMBERED: usize = 512;

/// The icon addresses of the projects the core has shown, so that asking for an icon does not
/// cost a request to the mod source. Clones share the same memory. Only the core ever reads
/// it: the interface sends a project, never an address.
#[derive(Debug, Clone, Default)]
pub struct IconAddresses(Arc<Mutex<HashMap<ProjectId, String>>>);

impl IconAddresses {
    /// An empty memory.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Remembers the icon address of `project`, if it has one.
    pub fn remember(&self, project: &ModProject) {
        let Some(address) = &project.icon_url else {
            return;
        };
        let mut known = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if known.len() >= MAX_REMEMBERED && !known.contains_key(&project.id) {
            known.clear();
        }
        known.insert(project.id.clone(), address.clone());
    }

    fn get(&self, project: &ProjectId) -> Option<String> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(project)
            .cloned()
    }
}

/// Gives the icon of a project.
pub struct GetModIcon<S, I> {
    source: S,
    icons: I,
    addresses: IconAddresses,
}

impl<S: ModSource, I: ModIcons> GetModIcon<S, I> {
    /// The use case over `source` and the icon cache `icons`, using the addresses already
    /// known in `addresses`.
    #[must_use]
    pub fn new(source: S, icons: I, addresses: IconAddresses) -> Self {
        Self {
            source,
            icons,
            addresses,
        }
    }

    /// The icon of `project` as a `data:` URL. It comes from the disk cache when it was
    /// downloaded before; otherwise it is downloaded now.
    ///
    /// # Errors
    /// Returns [`ModsError::NoIcon`] when the project has none, an [`IconError`](crate::ports::IconError) when it
    /// cannot be provided (the interface then shows a placeholder), or the failure of the mod
    /// source when the address had to be asked for.
    pub async fn execute(&self, project: &ProjectId) -> Result<String, ModsError> {
        let image = if let Some(image) = self.icons.cached(project)? {
            image
        } else {
            let address = self.address_of(project).await?;
            self.icons.fetch(project, &address).await?
        };
        Ok(data_url(image.kind, &image.bytes))
    }

    async fn address_of(&self, project: &ProjectId) -> Result<String, ModsError> {
        if let Some(address) = self.addresses.get(project) {
            return Ok(address);
        }
        let found = self
            .source
            .project(project)
            .await
            .map_err(|error| match error {
                ModSourceError::NotFound => ModsError::UnknownProject(project.clone()),
                other => ModsError::Source(other),
            })?;
        self.addresses.remember(&found);
        found.icon_url.ok_or(ModsError::NoIcon)
    }
}
