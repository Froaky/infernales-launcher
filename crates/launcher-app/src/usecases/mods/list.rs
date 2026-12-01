//! Use case: the mods of an instance, as the folder and `mods.json` describe them.

use launcher_domain::instance::InstanceId;
use launcher_domain::mods::{ExternalMod, InstalledMod};

use super::ModsError;
use crate::ports::{InstanceModsStore, InstanceRepository, ModFiles};

/// A mod Infernales installed, and whether its file is still where it left it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledModEntry {
    /// What `mods.json` remembers.
    pub installed: InstalledMod,
    /// Whether the file is in the `mods` folder. When it is not (the player deleted it),
    /// installing the mod again brings it back.
    pub is_present: bool,
}

/// Everything in the `mods` folder of an instance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstanceModsOverview {
    /// The mods Infernales installed, in the order they were installed.
    pub installed: Vec<InstalledModEntry>,
    /// The jars the player put there by hand. They are listed and never touched.
    pub external: Vec<ExternalMod>,
}

/// Lists the mods of an instance. It reads the disk only: no request is made.
pub struct ListInstanceMods<R, M, F> {
    instances: R,
    store: M,
    files: F,
}

impl<R: InstanceRepository, M: InstanceModsStore, F: ModFiles> ListInstanceMods<R, M, F> {
    /// The use case over the given ports.
    #[must_use]
    pub fn new(instances: R, store: M, files: F) -> Self {
        Self {
            instances,
            store,
            files,
        }
    }

    /// The mods of the instance `id`.
    ///
    /// # Errors
    /// Returns the reason the instance, its list of mods or its `mods` folder cannot be read.
    pub fn execute(&self, id: &InstanceId) -> Result<InstanceModsOverview, ModsError> {
        self.instances.get(id)?;
        let installed = self.store.load(id)?;
        let jars = self.files.list(id)?;
        let external = installed.external_among(&jars);
        let entries = installed
            .all()
            .iter()
            .map(|kept| InstalledModEntry {
                is_present: jars
                    .iter()
                    .any(|jar| jar.name.eq_ignore_ascii_case(kept.file_name.as_str())),
                installed: kept.clone(),
            })
            .collect();
        Ok(InstanceModsOverview {
            installed: entries,
            external,
        })
    }
}
