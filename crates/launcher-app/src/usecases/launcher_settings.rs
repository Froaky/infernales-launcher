//! Use cases of the launcher settings: read them and change them.

use launcher_domain::settings::LauncherSettings;

use crate::ports::{SettingsStore, SettingsStoreError, SystemLocale};

/// Reads the settings of the launcher.
pub struct GetSettings<S, L> {
    store: S,
    locale: L,
}

impl<S: SettingsStore, L: SystemLocale> GetSettings<S, L> {
    /// The use case over `store`, guessing the language from `locale` until the player picks one.
    #[must_use]
    pub fn new(store: S, locale: L) -> Self {
        Self { store, locale }
    }

    /// The saved settings. When none were saved, or the file cannot be used (damaged, from a
    /// newer launcher, unreadable), the defaults: the interface must always be able to start.
    /// Saving still reports why a file cannot be replaced.
    #[must_use]
    pub fn execute(&self) -> LauncherSettings {
        match self.store.load() {
            Ok(Some(saved)) => saved,
            Ok(None) | Err(_) => LauncherSettings::for_system_locale(self.locale.tag().as_deref()),
        }
    }
}

/// Changes the settings of the launcher.
pub struct UpdateSettings<S> {
    store: S,
}

impl<S: SettingsStore> UpdateSettings<S> {
    /// The use case over `store`.
    #[must_use]
    pub fn new(store: S) -> Self {
        Self { store }
    }

    /// Saves `settings` as they are: both choices are always sent together.
    ///
    /// # Errors
    /// Returns [`SettingsStoreError::UnsupportedSchema`] when the file is from a newer
    /// launcher, or [`SettingsStoreError::Storage`] when it cannot be written.
    pub fn execute(
        &self,
        settings: LauncherSettings,
    ) -> Result<LauncherSettings, SettingsStoreError> {
        self.store.save(&settings)?;
        Ok(settings)
    }
}

#[cfg(test)]
mod tests {
    use launcher_domain::settings::{Language, OnGameStart};

    use super::*;
    use crate::testing::store_contract::Damage;
    use crate::testing::{FixedSystemLocale, InMemorySettingsStore};

    fn minimizing_in_english() -> LauncherSettings {
        LauncherSettings {
            language: Language::English,
            on_game_start: OnGameStart::Minimize,
        }
    }

    #[test]
    fn starts_with_the_system_language_and_the_window_left_alone() {
        let get = GetSettings::new(InMemorySettingsStore::new(), FixedSystemLocale::of("en-US"));

        assert_eq!(
            get.execute(),
            LauncherSettings {
                language: Language::English,
                on_game_start: OnGameStart::KeepOpen
            }
        );
    }

    #[test]
    fn falls_back_to_spanish_for_other_or_unknown_languages() {
        for locale in [FixedSystemLocale::of("de-DE"), FixedSystemLocale::unknown()] {
            let get = GetSettings::new(InMemorySettingsStore::new(), locale);

            assert_eq!(get.execute().language, Language::Spanish);
        }
    }

    #[test]
    fn the_saved_settings_win_over_the_system_language() {
        let store = InMemorySettingsStore::holding(minimizing_in_english());
        let get = GetSettings::new(&store, FixedSystemLocale::of("es-AR"));

        assert_eq!(get.execute(), minimizing_in_english());
    }

    #[test]
    fn uses_the_defaults_when_the_file_cannot_be_used() {
        for damage in [Damage::Corrupt, Damage::NewerSchema] {
            let store = InMemorySettingsStore::new();
            store.plant(damage);
            let get = GetSettings::new(&store, FixedSystemLocale::of("en-US"));

            assert_eq!(get.execute().language, Language::English, "{damage:?}");
        }
    }

    #[test]
    fn what_is_updated_is_what_is_read_next() {
        let store = InMemorySettingsStore::new();
        let update = UpdateSettings::new(&store);

        assert_eq!(
            update.execute(minimizing_in_english()),
            Ok(minimizing_in_english())
        );

        let get = GetSettings::new(&store, FixedSystemLocale::of("es-AR"));
        assert_eq!(get.execute(), minimizing_in_english());
    }

    #[test]
    fn refuses_to_overwrite_the_settings_of_a_newer_launcher() {
        let store = InMemorySettingsStore::new();
        store.plant(Damage::NewerSchema);

        let result = UpdateSettings::new(&store).execute(minimizing_in_english());

        assert!(matches!(
            result,
            Err(SettingsStoreError::UnsupportedSchema { .. })
        ));
    }
}
