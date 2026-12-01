//! Settings of the launcher itself, as opposed to the settings of one instance.
//!
//! Only two things are chosen so far: the language of the interface and what the launcher does
//! with its window when the game opens.

/// A language of the interface.
///
/// # Examples
///
/// ```
/// use launcher_domain::settings::Language;
///
/// assert_eq!(Language::from_code("en"), Some(Language::English));
/// assert_eq!(Language::from_system_locale("es_AR.UTF-8"), Some(Language::Spanish));
/// assert_eq!(Language::from_system_locale("pt-BR"), None);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    /// Spanish, `es`.
    Spanish,
    /// English, `en`.
    English,
}

impl Language {
    /// Used when the system language is neither of the two.
    pub const FALLBACK: Self = Self::Spanish;

    /// The two-letter code written to disk and shown to the interface.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Spanish => "es",
            Self::English => "en",
        }
    }

    /// The language of a two-letter `code`, exactly as [`Language::code`] writes it.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "es" => Some(Self::Spanish),
            "en" => Some(Self::English),
            _ => None,
        }
    }

    /// The language of a system locale tag such as `es-AR`, `en_US.UTF-8` or `EN`: its primary
    /// subtag, without case. `None` for any other language.
    #[must_use]
    pub fn from_system_locale(tag: &str) -> Option<Self> {
        let primary = tag.split(['-', '_', '.', '@']).next().unwrap_or(tag);
        Self::from_code(&primary.trim().to_ascii_lowercase())
    }
}

/// What the launcher does with its window when the game opens.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum OnGameStart {
    /// Nothing: the window stays as it is.
    #[default]
    KeepOpen,
    /// The window is minimized, and comes back when the game closes.
    Minimize,
    /// The window is closed to free its memory; the launcher exits when the game does.
    Close,
}

impl OnGameStart {
    /// The name written to disk and shown to the interface.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::KeepOpen => "keep_open",
            Self::Minimize => "minimize",
            Self::Close => "close",
        }
    }

    /// The choice named `code`, exactly as [`OnGameStart::code`] writes it.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "keep_open" => Some(Self::KeepOpen),
            "minimize" => Some(Self::Minimize),
            "close" => Some(Self::Close),
            _ => None,
        }
    }
}

/// The settings of the launcher.
///
/// # Examples
///
/// ```
/// use launcher_domain::settings::{Language, LauncherSettings, OnGameStart};
///
/// let settings = LauncherSettings::for_system_locale(Some("en-GB"));
/// assert_eq!(settings.language, Language::English);
/// assert_eq!(settings.on_game_start, OnGameStart::KeepOpen);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LauncherSettings {
    /// The language of the interface.
    pub language: Language,
    /// What happens to the window when the game opens.
    pub on_game_start: OnGameStart,
}

impl LauncherSettings {
    /// The settings of a launcher that was never configured: the system language when it is
    /// one the interface has, Spanish otherwise, and the window left alone.
    #[must_use]
    pub fn for_system_locale(locale: Option<&str>) -> Self {
        Self {
            language: locale
                .and_then(Language::from_system_locale)
                .unwrap_or(Language::FALLBACK),
            on_game_start: OnGameStart::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_language_of_common_locale_tags() {
        for (tag, language) in [
            ("es", Language::Spanish),
            ("es-AR", Language::Spanish),
            ("es_ES.UTF-8", Language::Spanish),
            ("ES-mx", Language::Spanish),
            ("en", Language::English),
            ("en-US", Language::English),
            ("en_GB.UTF-8", Language::English),
            ("en_US@posix", Language::English),
        ] {
            assert_eq!(Language::from_system_locale(tag), Some(language), "{tag}");
        }
    }

    #[test]
    fn does_not_guess_other_languages() {
        for tag in ["", "pt-BR", "fr_FR", "C", "POSIX", "esperanto", "-es", "e"] {
            assert_eq!(Language::from_system_locale(tag), None, "{tag:?}");
        }
    }

    #[test]
    fn codes_round_trip() {
        for language in [Language::Spanish, Language::English] {
            assert_eq!(Language::from_code(language.code()), Some(language));
        }
        for choice in [
            OnGameStart::KeepOpen,
            OnGameStart::Minimize,
            OnGameStart::Close,
        ] {
            assert_eq!(OnGameStart::from_code(choice.code()), Some(choice));
        }
        assert_eq!(Language::from_code("EN"), None);
        assert_eq!(OnGameStart::from_code("exit"), None);
    }

    #[test]
    fn defaults_to_the_system_language_or_spanish_and_keeps_the_window() {
        let english = LauncherSettings::for_system_locale(Some("en-US"));
        let other = LauncherSettings::for_system_locale(Some("de-DE"));
        let unknown = LauncherSettings::for_system_locale(None);

        assert_eq!(english.language, Language::English);
        assert_eq!(other.language, Language::Spanish);
        assert_eq!(unknown.language, Language::Spanish);
        for settings in [english, other, unknown] {
            assert_eq!(settings.on_game_start, OnGameStart::KeepOpen);
        }
    }
}
