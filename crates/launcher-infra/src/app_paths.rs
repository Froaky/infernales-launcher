//! Where Infernales keeps its data on each operating system. Every path starts here.

use std::ffi::OsString;
use std::path::PathBuf;

const APP_FOLDER: &str = "Infernales";
/// Replaces the standard data folder, for tests of the whole app against a temporary folder.
pub const DATA_DIR_VARIABLE: &str = "INFERNALES_DATA_DIR";
const APP_FOLDER_UNIX: &str = "infernales";

/// The folders of Infernales.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppPaths {
    data: PathBuf,
}

/// The data folder could not be determined.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "the environment variable {name} is not set or not an absolute path, so the data folder is unknown"
)]
pub struct UnknownDataFolder {
    /// The missing or invalid variable.
    pub name: &'static str,
}

impl AppPaths {
    /// Uses `data` as the data folder (for example from `--dir`).
    #[must_use]
    pub fn at(data: impl Into<PathBuf>) -> Self {
        Self { data: data.into() }
    }

    /// The standard data folder of this system:
    /// - Windows: `%APPDATA%\Infernales`;
    /// - macOS: `~/Library/Application Support/Infernales`;
    /// - others: `$XDG_DATA_HOME/infernales`, or `~/.local/share/infernales`.
    ///
    /// [`DATA_DIR_VARIABLE`] (`INFERNALES_DATA_DIR`) replaces it when set; it must be an
    /// absolute path.
    ///
    /// # Errors
    /// Returns [`UnknownDataFolder`] when the variable that locates it is not set, or when
    /// `INFERNALES_DATA_DIR` is not absolute.
    pub fn from_environment() -> Result<Self, UnknownDataFolder> {
        data_folder(std::env::consts::OS, std::env::var_os::<&str>).map(Self::at)
    }

    /// The data folder; installed files go under it as described in `docs/PLANIFICACION.md`.
    #[must_use]
    pub fn data_dir(&self) -> &std::path::Path {
        &self.data
    }
}

/// The folder of the user (`%USERPROFILE%` on Windows, `$HOME` elsewhere), or `None` when the
/// system does not say. The launcher only uses it to keep it out of log files.
#[must_use]
pub fn home_folder() -> Option<String> {
    home_folder_of(std::env::consts::OS, std::env::var_os::<&str>)
}

fn home_folder_of(os: &str, variable: impl Fn(&'static str) -> Option<OsString>) -> Option<String> {
    let name = if os == "windows" {
        "USERPROFILE"
    } else {
        "HOME"
    };
    variable(name)
        .and_then(|home| home.into_string().ok())
        .filter(|home| !home.trim().is_empty())
}

fn data_folder(
    os: &str,
    variable: impl Fn(&'static str) -> Option<OsString>,
) -> Result<PathBuf, UnknownDataFolder> {
    if let Some(chosen) = variable(DATA_DIR_VARIABLE).map(PathBuf::from) {
        return if chosen.is_absolute() {
            Ok(chosen)
        } else {
            Err(UnknownDataFolder {
                name: DATA_DIR_VARIABLE,
            })
        };
    }
    standard_data_folder(os, variable)
}

fn standard_data_folder(
    os: &str,
    variable: impl Fn(&'static str) -> Option<OsString>,
) -> Result<PathBuf, UnknownDataFolder> {
    let require = |name| {
        variable(name)
            .map(PathBuf::from)
            .ok_or(UnknownDataFolder { name })
    };
    match os {
        "windows" => Ok(require("APPDATA")?.join(APP_FOLDER)),
        "macos" => Ok(require("HOME")?
            .join("Library")
            .join("Application Support")
            .join(APP_FOLDER)),
        _ => {
            // The XDG specification says relative values must be ignored.
            let xdg = variable("XDG_DATA_HOME")
                .map(PathBuf::from)
                .filter(|path| path.is_absolute());
            let base = match xdg {
                Some(base) => base,
                None => require("HOME")?.join(".local").join("share"),
            };
            Ok(base.join(APP_FOLDER_UNIX))
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    fn variables<'a>(
        pairs: &'a [(&'static str, &'a str)],
    ) -> impl Fn(&'static str) -> Option<OsString> + 'a {
        |name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| OsString::from(value))
        }
    }

    #[test]
    fn finds_the_home_folder_of_each_system() {
        let home = variables(&[("USERPROFILE", "C:/Users/a"), ("HOME", "/home/a")]);

        assert_eq!(
            home_folder_of("windows", &home),
            Some("C:/Users/a".to_owned())
        );
        assert_eq!(home_folder_of("linux", &home), Some("/home/a".to_owned()));
        assert_eq!(home_folder_of("macos", variables(&[])), None);
        assert_eq!(home_folder_of("linux", variables(&[("HOME", "  ")])), None);
    }

    #[test]
    fn uses_appdata_on_windows() {
        let folder = data_folder(
            "windows",
            variables(&[("APPDATA", "C:/Users/a/AppData/Roaming")]),
        );
        assert_eq!(
            folder.unwrap(),
            Path::new("C:/Users/a/AppData/Roaming").join("Infernales")
        );
    }

    #[test]
    fn uses_application_support_on_macos() {
        let folder = data_folder("macos", variables(&[("HOME", "/Users/a")]));
        assert_eq!(
            folder.unwrap(),
            Path::new("/Users/a/Library/Application Support/Infernales")
        );
    }

    // "/data" is only an absolute path on Unix hosts.
    #[cfg(unix)]
    #[test]
    fn prefers_an_absolute_xdg_data_home_on_linux() {
        let folder = data_folder(
            "linux",
            variables(&[("XDG_DATA_HOME", "/data"), ("HOME", "/home/a")]),
        );
        assert_eq!(folder.unwrap(), Path::new("/data/infernales"));
    }

    #[test]
    fn falls_back_to_local_share_on_linux() {
        let folder = data_folder(
            "linux",
            variables(&[("XDG_DATA_HOME", "relative"), ("HOME", "/home/a")]),
        );
        assert_eq!(
            folder.unwrap(),
            Path::new("/home/a/.local/share/infernales")
        );
    }

    #[test]
    fn reports_the_missing_variable() {
        assert_eq!(
            data_folder("windows", variables(&[])),
            Err(UnknownDataFolder { name: "APPDATA" })
        );
        assert_eq!(
            data_folder("linux", variables(&[])),
            Err(UnknownDataFolder { name: "HOME" })
        );
    }

    #[test]
    fn prefers_an_absolute_infernales_data_dir() {
        let chosen = std::env::temp_dir().join("infernales-chosen");
        let text = chosen.to_str().unwrap();
        let folder = data_folder(
            "windows",
            variables(&[("INFERNALES_DATA_DIR", text), ("APPDATA", "C:/x")]),
        );
        assert_eq!(folder.unwrap(), chosen);
    }

    #[test]
    fn refuses_a_relative_infernales_data_dir() {
        assert_eq!(
            data_folder(
                "linux",
                variables(&[("INFERNALES_DATA_DIR", "relative"), ("HOME", "/h")])
            ),
            Err(UnknownDataFolder {
                name: "INFERNALES_DATA_DIR"
            })
        );
    }

    #[test]
    fn honours_an_explicit_folder() {
        assert_eq!(AppPaths::at("custom").data_dir(), Path::new("custom"));
    }
}
