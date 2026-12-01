//! Fakes of the settings store and of what the system says about the computer.

use std::sync::{Mutex, PoisonError};

use launcher_domain::instance::InstanceId;
use launcher_domain::settings::LauncherSettings;

use super::NEWER_SCHEMA;
use super::store_contract::Damage;
use crate::ports::{
    GameFolderCopier, InstanceStoreError, SettingsStore, SettingsStoreError, SystemLocale,
    SystemMemory,
};

/// A [`SettingsStore`] in memory.
#[derive(Debug)]
pub struct InMemorySettingsStore(Mutex<Result<Option<LauncherSettings>, SettingsStoreError>>);

impl InMemorySettingsStore {
    /// A store where nothing was saved yet.
    #[must_use]
    pub fn new() -> Self {
        Self(Mutex::new(Ok(None)))
    }

    /// A store that holds `settings`.
    #[must_use]
    pub fn holding(settings: LauncherSettings) -> Self {
        Self(Mutex::new(Ok(Some(settings))))
    }

    /// Plants a damaged settings file.
    pub fn plant(&self, damage: Damage) {
        let error = match damage {
            Damage::Corrupt => SettingsStoreError::Corrupt,
            Damage::NewerSchema => SettingsStoreError::UnsupportedSchema {
                version: NEWER_SCHEMA,
            },
        };
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Err(error);
    }
}

impl Default for InMemorySettingsStore {
    fn default() -> Self {
        Self::new()
    }
}

impl SettingsStore for InMemorySettingsStore {
    fn load(&self) -> Result<Option<LauncherSettings>, SettingsStoreError> {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn save(&self, settings: &LauncherSettings) -> Result<(), SettingsStoreError> {
        let mut stored = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Err(newer @ SettingsStoreError::UnsupportedSchema { .. }) = *stored {
            return Err(newer);
        }
        *stored = Ok(Some(*settings));
        Ok(())
    }
}

/// A [`SystemMemory`] that reports a fixed amount, or nothing.
#[derive(Debug, Clone, Copy)]
pub struct FixedSystemMemory(Option<u32>);

impl FixedSystemMemory {
    /// A computer with `megabytes` of memory.
    #[must_use]
    pub const fn of(megabytes: u32) -> Self {
        Self(Some(megabytes))
    }

    /// A computer whose memory cannot be read.
    #[must_use]
    pub const fn unknown() -> Self {
        Self(None)
    }
}

impl SystemMemory for FixedSystemMemory {
    fn total_mb(&self) -> Option<u32> {
        self.0
    }
}

/// A [`SystemLocale`] that reports a fixed tag, or nothing.
#[derive(Debug, Clone)]
pub struct FixedSystemLocale(Option<String>);

impl FixedSystemLocale {
    /// A system set to `tag`.
    #[must_use]
    pub fn of(tag: &str) -> Self {
        Self(Some(tag.to_owned()))
    }

    /// A system whose language cannot be read.
    #[must_use]
    pub const fn unknown() -> Self {
        Self(None)
    }
}

impl SystemLocale for FixedSystemLocale {
    fn tag(&self) -> Option<String> {
        self.0.clone()
    }
}

/// A [`GameFolderCopier`] that records each copy, and can be made to fail.
#[derive(Debug, Default)]
pub struct RecordingGameFolderCopier {
    copies: Mutex<Vec<(InstanceId, InstanceId)>>,
    is_failing: Mutex<bool>,
}

impl RecordingGameFolderCopier {
    /// A copier that succeeds.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Makes every copy from now on fail with a storage error.
    pub fn fail_from_now_on(&self) {
        *self
            .is_failing
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = true;
    }

    /// The copies made, as (source, destination).
    #[must_use]
    pub fn copies(&self) -> Vec<(InstanceId, InstanceId)> {
        self.copies
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl GameFolderCopier for RecordingGameFolderCopier {
    fn copy_game(&self, from: &InstanceId, to: &InstanceId) -> Result<(), InstanceStoreError> {
        if *self
            .is_failing
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
        {
            return Err(InstanceStoreError::Storage);
        }
        self.copies
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((from.clone(), to.clone()));
        Ok(())
    }
}
