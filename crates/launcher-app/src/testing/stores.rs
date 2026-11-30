//! Fakes of the instance and account stores, the wall clock and the identifier source.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};

use launcher_domain::account::PlayerName;
use launcher_domain::instance::{Instance, InstanceId, Timestamp};

use super::store_contract::Damage;
use crate::ports::{
    AccountStore, AccountStoreError, InstanceEntry, InstanceIds, InstanceRepository,
    InstanceStoreError, LegacyGameFolders, WallClock,
};

/// The format version a planted "newer" file claims.
pub const NEWER_SCHEMA: u32 = 99;

fn damage_error(damage: Damage) -> InstanceStoreError {
    match damage {
        Damage::Corrupt => InstanceStoreError::Corrupt,
        Damage::NewerSchema => InstanceStoreError::UnsupportedSchema {
            version: NEWER_SCHEMA,
        },
    }
}

/// An [`InstanceRepository`] in memory. It can also hold damaged instances.
#[derive(Debug, Default)]
pub struct InMemoryInstances {
    stored: Mutex<BTreeMap<InstanceId, Result<Instance, InstanceStoreError>>>,
    is_failing: Mutex<bool>,
}

impl InMemoryInstances {
    /// An empty repository.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A repository with `instances` in it.
    #[must_use]
    pub fn with(instances: impl IntoIterator<Item = Instance>) -> Self {
        let repository = Self::new();
        for instance in instances {
            repository.lock().insert(instance.id.clone(), Ok(instance));
        }
        repository
    }

    /// Plants a damaged instance `id`, as a broken file on disk would be.
    pub fn plant(&self, id: &InstanceId, damage: Damage) {
        self.lock().insert(id.clone(), Err(damage_error(damage)));
    }

    /// From now on every operation fails with [`InstanceStoreError::Storage`].
    pub fn fail_from_now_on(&self) {
        *self
            .is_failing
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = true;
    }

    fn lock(
        &self,
    ) -> std::sync::MutexGuard<'_, BTreeMap<InstanceId, Result<Instance, InstanceStoreError>>> {
        self.stored.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn check_storage(&self) -> Result<(), InstanceStoreError> {
        if *self
            .is_failing
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
        {
            return Err(InstanceStoreError::Storage);
        }
        Ok(())
    }
}

impl InstanceRepository for InMemoryInstances {
    fn list(&self) -> Result<Vec<InstanceEntry>, InstanceStoreError> {
        self.check_storage()?;
        Ok(self
            .lock()
            .iter()
            .map(|(id, stored)| match stored {
                Ok(instance) => InstanceEntry::Readable(instance.clone()),
                Err(problem) => InstanceEntry::Broken {
                    id: id.clone(),
                    problem: *problem,
                },
            })
            .collect())
    }

    fn get(&self, id: &InstanceId) -> Result<Instance, InstanceStoreError> {
        self.check_storage()?;
        self.lock()
            .get(id)
            .cloned()
            .unwrap_or(Err(InstanceStoreError::NotFound))
    }

    fn save(&self, instance: &Instance) -> Result<(), InstanceStoreError> {
        self.check_storage()?;
        self.lock()
            .insert(instance.id.clone(), Ok(instance.clone()));
        Ok(())
    }

    fn delete(&self, id: &InstanceId) -> Result<(), InstanceStoreError> {
        self.check_storage()?;
        self.lock()
            .remove(id)
            .map(|_| ())
            .ok_or(InstanceStoreError::NotFound)
    }
}

/// An [`AccountStore`] in memory.
#[derive(Debug)]
pub struct InMemoryAccountStore(Mutex<Result<Option<PlayerName>, AccountStoreError>>);

impl InMemoryAccountStore {
    /// A store where no account was chosen yet.
    #[must_use]
    pub fn new() -> Self {
        Self(Mutex::new(Ok(None)))
    }

    /// Plants a damaged account file.
    pub fn plant(&self, damage: Damage) {
        let error = match damage {
            Damage::Corrupt => AccountStoreError::Corrupt,
            Damage::NewerSchema => AccountStoreError::UnsupportedSchema {
                version: NEWER_SCHEMA,
            },
        };
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Err(error);
    }
}

impl Default for InMemoryAccountStore {
    fn default() -> Self {
        Self::new()
    }
}

impl AccountStore for InMemoryAccountStore {
    fn load(&self) -> Result<Option<PlayerName>, AccountStoreError> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn save(&self, name: &PlayerName) -> Result<(), AccountStoreError> {
        let mut stored = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Err(newer @ AccountStoreError::UnsupportedSchema { .. }) = *stored {
            return Err(newer);
        }
        *stored = Ok(Some(name.clone()));
        Ok(())
    }
}

/// A [`WallClock`] that shows a fixed moment until moved.
#[derive(Debug)]
pub struct FixedWallClock(AtomicU64);

impl FixedWallClock {
    /// A clock at `seconds` after the Unix epoch.
    #[must_use]
    pub fn at(seconds: u64) -> Self {
        Self(AtomicU64::new(seconds))
    }

    /// Moves the clock to `seconds` after the Unix epoch.
    pub fn set(&self, seconds: u64) {
        self.0.store(seconds, Ordering::Relaxed);
    }
}

impl WallClock for FixedWallClock {
    fn now(&self) -> Timestamp {
        Timestamp::from_unix_seconds(self.0.load(Ordering::Relaxed))
    }
}

/// [`InstanceIds`] that counts from 1: `0000000000000001`, `0000000000000002`…
#[derive(Debug, Default)]
pub struct SequentialIds(AtomicU64);

impl SequentialIds {
    /// Identifiers starting at 1.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl InstanceIds for SequentialIds {
    fn new_id(&self) -> InstanceId {
        InstanceId::from_bits(self.0.fetch_add(1, Ordering::Relaxed) + 1)
    }
}

/// [`LegacyGameFolders`] that knows which legacy folders exist and records what it adopts.
#[derive(Debug, Default)]
pub struct RecordingLegacyFolders {
    present: Mutex<Vec<String>>,
    adopted: Mutex<Vec<(String, InstanceId)>>,
}

impl RecordingLegacyFolders {
    /// Legacy folders named after each of `names`.
    #[must_use]
    pub fn with(names: &[&str]) -> Self {
        Self {
            present: Mutex::new(names.iter().map(|name| (*name).to_owned()).collect()),
            adopted: Mutex::default(),
        }
    }

    /// The folders adopted so far, with the instance that adopted each one.
    #[must_use]
    pub fn adopted(&self) -> Vec<(String, InstanceId)> {
        self.adopted
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl LegacyGameFolders for RecordingLegacyFolders {
    fn adopt(&self, legacy_name: &str, id: &InstanceId) -> Result<bool, InstanceStoreError> {
        let mut present = self.present.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(position) = present.iter().position(|name| name == legacy_name) else {
            return Ok(false);
        };
        present.remove(position);
        self.adopted
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((legacy_name.to_owned(), id.clone()));
        Ok(true)
    }
}
