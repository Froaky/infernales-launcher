//! Where Infernales keeps its data on each operating system. Every path starts here.

use std::ffi::OsString;
use std::path::PathBuf;

const APP_FOLDER: &str = "Infernales";
const APP_FOLDER_UNIX: &str = "infernales";

/// The folders of Infernales.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppPaths {
    data: PathBuf,
}

/// The data folder could not be determined.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the environment variable {name} is not set, so the data folder is unknown")]
pub struct UnknownDataFolder {
    /// The missing variable.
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
    /// # Errors
    /// Returns [`UnknownDataFolder`] when the variable that locates it is not set.
    pub fn from_environment() -> Result<Self, UnknownDataFolder> {
        data_folder(std::env::consts::OS, std::env::var_os::<&str>).map(Self::at)
    }

    /// The data folder; installed files go under it as described in `docs/PLANIFICACION.md`.
    #[must_use]
    pub fn data_dir(&self) -> &std::path::Path {
        &self.data
    }
}

fn data_folder(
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
    fn honours_an_explicit_folder() {
        assert_eq!(AppPaths::at("custom").data_dir(), Path::new("custom"));
    }
}
