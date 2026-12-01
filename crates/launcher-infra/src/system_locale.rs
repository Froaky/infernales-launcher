//! The language the operating system is set to.
//!
//! Linux reads the usual environment variables. macOS asks `defaults` and Windows asks `reg`,
//! both as programs with their arguments as a list (never through a shell), because neither
//! answers without a call to the system API, which `unsafe` rules out here. It is asked once:
//! the answer is only a first guess until the player chooses a language.

#[cfg(any(windows, target_os = "macos"))]
use std::process::{Command, Stdio};
use std::sync::OnceLock;

use launcher_app::ports::SystemLocale;

/// Variables that name the language of the session, in the order the C library reads them.
const ENVIRONMENT_VARIABLES: [&str; 3] = ["LC_ALL", "LC_MESSAGES", "LANG"];
/// The registry key and values where Windows keeps the language of its interface, and then the
/// regional format, which is a fair guess when the first one is not set.
#[cfg(windows)]
const WINDOWS_QUERIES: [(&str, &str); 2] = [
    ("HKCU\\Control Panel\\Desktop", "PreferredUILanguages"),
    ("HKCU\\Control Panel\\International", "LocaleName"),
];

/// [`SystemLocale`] over the real system.
#[derive(Debug, Default)]
pub struct OsSystemLocale {
    tag: OnceLock<Option<String>>,
}

impl OsSystemLocale {
    /// A reader that has not asked the system yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl SystemLocale for OsSystemLocale {
    fn tag(&self) -> Option<String> {
        self.tag.get_or_init(read_tag).clone()
    }
}

#[cfg(windows)]
fn read_tag() -> Option<String> {
    use std::os::windows::process::CommandExt;

    /// `CREATE_NO_WINDOW` from the Windows API: the process gets no console window.
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    WINDOWS_QUERIES.iter().find_map(|(key, value)| {
        let output = Command::new("reg.exe")
            .args(["query", key, "/v", value])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .ok()?;
        output
            .status
            .success()
            .then(|| parse_reg_value(&String::from_utf8_lossy(&output.stdout), value))
            .flatten()
    })
}

#[cfg(target_os = "macos")]
fn read_tag() -> Option<String> {
    let output = Command::new("/usr/bin/defaults")
        .args(["read", "-g", "AppleLocale"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let answer = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    (output.status.success() && !answer.is_empty())
        .then_some(answer)
        .or_else(|| locale_from_environment(|name| std::env::var(name).ok()))
}

#[cfg(not(any(windows, target_os = "macos")))]
fn read_tag() -> Option<String> {
    locale_from_environment(|name| std::env::var(name).ok())
}

/// The first locale the environment sets, ignoring the `C` and `POSIX` locales, which say
/// nothing about a language.
#[cfg_attr(windows, allow(dead_code))]
fn locale_from_environment(variable: impl Fn(&str) -> Option<String>) -> Option<String> {
    ENVIRONMENT_VARIABLES
        .iter()
        .filter_map(|name| variable(name))
        .map(|value| value.trim().to_owned())
        .find(|value| !value.is_empty() && value != "C" && value != "POSIX")
}

/// The data of the value `name` in the output of `reg query`, such as `es-AR` in
/// `    LocaleName    REG_SZ    es-AR`. A list of languages (`REG_MULTI_SZ`, items separated
/// by `\0`) gives its first one.
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
fn parse_reg_value(output: &str, name: &str) -> Option<String> {
    let line = output
        .lines()
        .map(str::trim)
        .find(|line| line.split_whitespace().next() == Some(name))?;
    let mut parts = line.split_whitespace();
    let _name = parts.next()?;
    let kind = parts.next()?;
    if !kind.starts_with("REG_") {
        return None;
    }
    let data = parts.next()?;
    let first = data.split("\\0").next().unwrap_or(data);
    (!first.is_empty()).then(|| first.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_first_locale_the_environment_sets() {
        let environment = |name: &str| match name {
            "LC_ALL" => Some(String::new()),
            "LC_MESSAGES" => Some("es_AR.UTF-8".to_owned()),
            "LANG" => Some("en_US.UTF-8".to_owned()),
            _ => None,
        };

        assert_eq!(
            locale_from_environment(environment),
            Some("es_AR.UTF-8".to_owned())
        );
    }

    #[test]
    fn ignores_the_c_and_posix_locales() {
        let environment = |name: &str| match name {
            "LC_ALL" => Some("C".to_owned()),
            "LANG" => Some("POSIX".to_owned()),
            _ => None,
        };

        assert_eq!(locale_from_environment(environment), None);
        assert_eq!(locale_from_environment(|_| None), None);
    }

    #[test]
    fn reads_a_registry_value() {
        let output = "\r\nHKEY_CURRENT_USER\\Control Panel\\International\r\n    LocaleName    REG_SZ    es-AR\r\n\r\n";

        assert_eq!(
            parse_reg_value(output, "LocaleName"),
            Some("es-AR".to_owned())
        );
    }

    #[test]
    fn takes_the_first_language_of_a_list() {
        let output = "    PreferredUILanguages    REG_MULTI_SZ    en-US\\0es-AR\r\n";

        assert_eq!(
            parse_reg_value(output, "PreferredUILanguages"),
            Some("en-US".to_owned())
        );
    }

    #[test]
    fn refuses_output_without_the_value() {
        for output in [
            "",
            "ERROR: The system was unable to find the specified registry key or value.",
            "    Other    REG_SZ    es-AR",
            "    LocaleName    NOT_A_TYPE    es-AR",
            "    LocaleName    REG_SZ",
        ] {
            assert_eq!(parse_reg_value(output, "LocaleName"), None, "{output:?}");
        }
    }
}
