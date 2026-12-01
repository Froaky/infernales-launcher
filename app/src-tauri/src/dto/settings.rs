//! Shapes of the settings of the launcher.

use launcher_domain::settings::{Language, LauncherSettings, OnGameStart};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// A language of the interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub enum LanguageDto {
    /// Spanish.
    #[serde(rename = "es")]
    #[ts(rename = "es")]
    Spanish,
    /// English.
    #[serde(rename = "en")]
    #[ts(rename = "en")]
    English,
}

/// What the launcher does with its window when the game opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub enum OnGameStartDto {
    /// Nothing: the window stays as it is.
    KeepOpen,
    /// The window is minimized and comes back when the game closes.
    Minimize,
    /// The window is closed to free its memory; the launcher exits when the game does.
    Close,
}

/// The settings of the launcher. Both are always sent together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct SettingsDto {
    /// The language of the interface.
    pub language: LanguageDto,
    /// What happens to the window when the game opens.
    pub on_game_start: OnGameStartDto,
}

impl From<Language> for LanguageDto {
    fn from(language: Language) -> Self {
        match language {
            Language::Spanish => Self::Spanish,
            Language::English => Self::English,
        }
    }
}

impl From<LanguageDto> for Language {
    fn from(language: LanguageDto) -> Self {
        match language {
            LanguageDto::Spanish => Self::Spanish,
            LanguageDto::English => Self::English,
        }
    }
}

impl From<OnGameStart> for OnGameStartDto {
    fn from(choice: OnGameStart) -> Self {
        match choice {
            OnGameStart::KeepOpen => Self::KeepOpen,
            OnGameStart::Minimize => Self::Minimize,
            OnGameStart::Close => Self::Close,
        }
    }
}

impl From<OnGameStartDto> for OnGameStart {
    fn from(choice: OnGameStartDto) -> Self {
        match choice {
            OnGameStartDto::KeepOpen => Self::KeepOpen,
            OnGameStartDto::Minimize => Self::Minimize,
            OnGameStartDto::Close => Self::Close,
        }
    }
}

impl From<LauncherSettings> for SettingsDto {
    fn from(settings: LauncherSettings) -> Self {
        Self {
            language: settings.language.into(),
            on_game_start: settings.on_game_start.into(),
        }
    }
}

impl From<SettingsDto> for LauncherSettings {
    fn from(settings: SettingsDto) -> Self {
        Self {
            language: settings.language.into(),
            on_game_start: settings.on_game_start.into(),
        }
    }
}
