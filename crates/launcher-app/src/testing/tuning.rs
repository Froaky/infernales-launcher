//! Fakes of the ports tuning needs: the hardware probe, the corrections store, `options.txt`
//! and the backups.

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use launcher_domain::hardware::HardwareProfile;
use launcher_domain::instance::{Instance, InstanceId, Timestamp};
use launcher_domain::tuning::{GameOptions, OptionChange, OptionKey};

use super::store_contract::Damage;
use super::{InMemoryInstances, NEWER_SCHEMA};
use crate::ports::{
    GameOptionsError, GameOptionsStore, HardwareCorrectionError, HardwareCorrectionStore,
    HardwareProbe, InstanceRepository, TuningBackup, TuningBackupError, TuningBackups,
};

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A [`HardwareProbe`] that reports a fixed profile.
#[derive(Debug, Clone)]
pub struct FixedHardwareProbe(HardwareProfile);

impl FixedHardwareProbe {
    /// A computer that is exactly `profile` (its memory is unset: it comes from
    /// [`SystemMemory`](crate::ports::SystemMemory)).
    #[must_use]
    pub fn of(profile: HardwareProfile) -> Self {
        Self(profile)
    }

    /// A computer nothing could be read from.
    #[must_use]
    pub fn unreadable() -> Self {
        Self(HardwareProfile::default())
    }
}

impl HardwareProbe for FixedHardwareProbe {
    fn probe(&self) -> HardwareProfile {
        self.0.clone()
    }
}

/// A [`HardwareCorrectionStore`] in memory.
#[derive(Debug)]
pub struct InMemoryHardwareCorrections(
    Mutex<Result<Option<HardwareProfile>, HardwareCorrectionError>>,
);

impl InMemoryHardwareCorrections {
    /// A store where nothing was corrected yet.
    #[must_use]
    pub fn new() -> Self {
        Self(Mutex::new(Ok(None)))
    }

    /// A store that holds `correction`.
    #[must_use]
    pub fn holding(correction: HardwareProfile) -> Self {
        Self(Mutex::new(Ok(Some(correction))))
    }

    /// Plants a damaged file.
    pub fn plant(&self, damage: Damage) {
        let error = match damage {
            Damage::Corrupt => HardwareCorrectionError::Corrupt,
            Damage::NewerSchema => HardwareCorrectionError::UnsupportedSchema {
                version: NEWER_SCHEMA,
            },
        };
        *locked(&self.0) = Err(error);
    }
}

impl Default for InMemoryHardwareCorrections {
    fn default() -> Self {
        Self::new()
    }
}

impl HardwareCorrectionStore for InMemoryHardwareCorrections {
    fn load(&self) -> Result<Option<HardwareProfile>, HardwareCorrectionError> {
        locked(&self.0).clone()
    }

    fn save(&self, correction: &HardwareProfile) -> Result<(), HardwareCorrectionError> {
        let mut stored = locked(&self.0);
        if let Err(newer @ HardwareCorrectionError::UnsupportedSchema { .. }) = *stored {
            return Err(newer);
        }
        *stored = Ok(Some(correction.clone()));
        Ok(())
    }
}

/// The four keys of an `options.txt`, or `None` when the game has not written the file.
type OptionValues = Option<BTreeMap<OptionKey, String>>;

/// A [`GameOptionsStore`] in memory.
#[derive(Debug, Default)]
pub struct InMemoryGameOptions {
    files: Mutex<BTreeMap<InstanceId, OptionValues>>,
    unreadable: Mutex<Vec<InstanceId>>,
    is_failing: Mutex<bool>,
}

impl InMemoryGameOptions {
    /// A store where no instance has an `options.txt`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Gives `instance` an `options.txt` with these keys.
    pub fn seed(&self, instance: &InstanceId, values: &[(OptionKey, &str)]) {
        let values = values
            .iter()
            .map(|(key, value)| (*key, (*value).to_owned()))
            .collect();
        locked(&self.files).insert(instance.clone(), Some(values));
    }

    /// Makes the file of `instance` something that is not text.
    pub fn plant_unreadable(&self, instance: &InstanceId) {
        locked(&self.unreadable).push(instance.clone());
    }

    /// From now on every update fails with [`GameOptionsError::Storage`].
    pub fn fail_updates_from_now_on(&self) {
        *locked(&self.is_failing) = true;
    }

    /// The values of `instance`, as a test compares them before and after.
    #[must_use]
    pub fn snapshot(&self, instance: &InstanceId) -> OptionValues {
        locked(&self.files).get(instance).cloned().flatten()
    }

    /// Puts back what [`snapshot`](Self::snapshot) returned: no file at all when it is `None`.
    pub fn restore_snapshot(&self, instance: &InstanceId, values: OptionValues) {
        locked(&self.files).insert(instance.clone(), values);
    }

    fn is_unreadable(&self, instance: &InstanceId) -> bool {
        locked(&self.unreadable).contains(instance)
    }
}

impl GameOptionsStore for InMemoryGameOptions {
    fn read(&self, instance: &InstanceId) -> Result<Option<GameOptions>, GameOptionsError> {
        if self.is_unreadable(instance) {
            return Err(GameOptionsError::Unreadable);
        }
        Ok(self.snapshot(instance).map(|values| {
            GameOptions::from_pairs(
                values
                    .iter()
                    .map(|(key, value)| (key.name(), value.as_str())),
            )
        }))
    }

    fn update(
        &self,
        instance: &InstanceId,
        changes: &[OptionChange],
    ) -> Result<(), GameOptionsError> {
        if self.is_unreadable(instance) {
            return Err(GameOptionsError::Unreadable);
        }
        if *locked(&self.is_failing) {
            return Err(GameOptionsError::Storage);
        }
        let mut files = locked(&self.files);
        let values = files
            .entry(instance.clone())
            .or_default()
            .get_or_insert_with(BTreeMap::new);
        for change in changes {
            values.insert(change.key, change.value.clone());
        }
        Ok(())
    }
}

/// What a backup of the in-memory world holds: `instance.json` and `options.txt`.
type Copy = (Instance, OptionValues);

/// A [`TuningBackups`] over the in-memory instances and `options.txt` files it copies from.
#[derive(Debug)]
pub struct InMemoryTuningBackups<'a> {
    instances: &'a InMemoryInstances,
    options: &'a InMemoryGameOptions,
    copies: Mutex<BTreeMap<(InstanceId, Timestamp), Copy>>,
    is_failing: Mutex<bool>,
}

impl<'a> InMemoryTuningBackups<'a> {
    /// A store that copies the files of `instances` and `options`.
    #[must_use]
    pub fn over(instances: &'a InMemoryInstances, options: &'a InMemoryGameOptions) -> Self {
        Self {
            instances,
            options,
            copies: Mutex::new(BTreeMap::new()),
            is_failing: Mutex::new(false),
        }
    }

    /// From now on every call fails with [`TuningBackupError::Storage`].
    pub fn fail_from_now_on(&self) {
        *locked(&self.is_failing) = true;
    }

    /// How many copies of `instance` there are.
    #[must_use]
    pub fn count(&self, instance: &InstanceId) -> usize {
        locked(&self.copies)
            .keys()
            .filter(|(owner, _)| owner == instance)
            .count()
    }

    fn check_storage(&self) -> Result<(), TuningBackupError> {
        if *locked(&self.is_failing) {
            return Err(TuningBackupError::Storage);
        }
        Ok(())
    }
}

impl TuningBackups for InMemoryTuningBackups<'_> {
    fn create(
        &self,
        instance: &InstanceId,
        at: Timestamp,
    ) -> Result<TuningBackup, TuningBackupError> {
        self.check_storage()?;
        let current = self
            .instances
            .get(instance)
            .map_err(|_| TuningBackupError::Storage)?;
        let mut copies = locked(&self.copies);
        let mut taken_at = at;
        while copies.contains_key(&(instance.clone(), taken_at)) {
            taken_at = Timestamp::from_unix_seconds(taken_at.unix_seconds() + 1);
        }
        copies.insert(
            (instance.clone(), taken_at),
            (current, self.options.snapshot(instance)),
        );
        Ok(TuningBackup { taken_at })
    }

    fn latest(&self, instance: &InstanceId) -> Result<Option<TuningBackup>, TuningBackupError> {
        self.check_storage()?;
        Ok(locked(&self.copies)
            .keys()
            .filter(|(owner, _)| owner == instance)
            .map(|(_, taken_at)| TuningBackup {
                taken_at: *taken_at,
            })
            .max())
    }

    fn restore(
        &self,
        instance: &InstanceId,
        backup: &TuningBackup,
    ) -> Result<(), TuningBackupError> {
        self.check_storage()?;
        let (stored, options) = locked(&self.copies)
            .get(&(instance.clone(), backup.taken_at))
            .cloned()
            .ok_or(TuningBackupError::NotFound)?;
        self.instances
            .save(&stored)
            .map_err(|_| TuningBackupError::Storage)?;
        self.options.restore_snapshot(instance, options);
        Ok(())
    }

    fn discard(
        &self,
        instance: &InstanceId,
        backup: &TuningBackup,
    ) -> Result<(), TuningBackupError> {
        self.check_storage()?;
        locked(&self.copies).remove(&(instance.clone(), backup.taken_at));
        Ok(())
    }
}
