//! Keeps secrets and personal paths out of the log files of the game.
//!
//! A log file is something a player may attach to a bug report. It must not carry the session
//! token, nor where the player's own folders are, except the data folder of the launcher: that
//! one is already in every message the game prints about its files.

use std::borrow::Cow;

/// What replaces a secret.
const HIDDEN: &str = "<hidden>";
/// What replaces the folder of the player's user.
const HOME: &str = "<home>";
/// Secrets shorter than this are not hidden: replacing a one-character token such as the `0` of
/// an offline account would destroy the log without protecting anything.
const SHORTEST_SECRET: usize = 8;

/// Replaces secrets and personal folders in the lines of a log.
///
/// # Examples
///
/// ```
/// use launcher_domain::log_redaction::Redactor;
///
/// let redactor = Redactor::new(
///     vec!["s3cr3t-t0k3n".to_owned()],
///     Some("C:\\Users\\Ana"),
///     "C:\\Users\\Ana\\AppData\\Roaming\\Infernales",
/// );
/// assert_eq!(
///     redactor.redact("token s3cr3t-t0k3n in C:\\Users\\Ana\\Desktop\\a.txt"),
///     "token <hidden> in <home>\\Desktop\\a.txt"
/// );
/// assert_eq!(
///     redactor.redact("C:\\Users\\Ana\\AppData\\Roaming\\Infernales\\logs"),
///     "C:\\Users\\Ana\\AppData\\Roaming\\Infernales\\logs"
/// );
/// ```
#[derive(Debug, Clone)]
pub struct Redactor {
    secrets: Vec<String>,
    home: Vec<String>,
    data: Vec<String>,
}

impl Redactor {
    /// A redactor that hides `secrets`, and the folder `home` of the user everywhere except
    /// under `data_dir`. Paths are matched with either kind of slash and without regard to
    /// the case of letters.
    #[must_use]
    pub fn new(secrets: Vec<String>, home: Option<&str>, data_dir: &str) -> Self {
        Self {
            secrets: secrets
                .into_iter()
                .filter(|secret| secret.chars().count() >= SHORTEST_SECRET)
                .collect(),
            home: home
                .filter(|home| !home.trim().is_empty())
                .map(slash_variants)
                .unwrap_or_default(),
            data: slash_variants(data_dir),
        }
    }

    /// `line` without secrets and without personal folders.
    #[must_use]
    pub fn redact<'a>(&self, line: &'a str) -> Cow<'a, str> {
        let mut text = Cow::Borrowed(line);
        for secret in &self.secrets {
            if text.contains(secret.as_str()) {
                text = Cow::Owned(text.replace(secret.as_str(), HIDDEN));
            }
        }
        if let Some(hidden) = self.hide_home(&text) {
            text = Cow::Owned(hidden);
        }
        text
    }

    fn hide_home(&self, text: &str) -> Option<String> {
        let mut result = String::new();
        let mut copied = 0;
        let mut position = 0;
        while let Some(found) = text.get(position..).and_then(|rest| self.find_home(rest)) {
            let start = position + found.0;
            let end = start + found.1;
            if !self.is_inside_data(&text[start..]) {
                result.push_str(&text[copied..start]);
                result.push_str(HOME);
                copied = end;
            }
            position = end;
        }
        (copied > 0).then(|| {
            result.push_str(&text[copied..]);
            result
        })
    }

    /// The first place in `text` where a home folder starts: its offset and length.
    fn find_home(&self, text: &str) -> Option<(usize, usize)> {
        text.char_indices().find_map(|(offset, _)| {
            self.home
                .iter()
                .find(|home| starts_with_ignoring_case(&text[offset..], home))
                .map(|home| (offset, home.len()))
        })
    }

    fn is_inside_data(&self, text: &str) -> bool {
        self.data
            .iter()
            .any(|data| starts_with_ignoring_case(text, data))
    }
}

/// `path` as written and with the other kind of slash, without the one at the end.
fn slash_variants(path: &str) -> Vec<String> {
    let trimmed = path.trim_end_matches(['/', '\\']);
    let mut variants = vec![trimmed.to_owned()];
    for other in [trimmed.replace('\\', "/"), trimmed.replace('/', "\\")] {
        if !variants.contains(&other) {
            variants.push(other);
        }
    }
    variants
}

fn starts_with_ignoring_case(text: &str, prefix: &str) -> bool {
    text.get(..prefix.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(prefix))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATA: &str = "C:\\Users\\Ana\\AppData\\Roaming\\Infernales";

    fn redactor() -> Redactor {
        Redactor::new(
            vec!["abcdef123456".to_owned()],
            Some("C:\\Users\\Ana"),
            DATA,
        )
    }

    #[test]
    fn hides_the_session_token_wherever_it_appears() {
        assert_eq!(
            redactor().redact("--accessToken abcdef123456 / token:abcdef123456:uuid"),
            "--accessToken <hidden> / token:<hidden>:uuid"
        );
    }

    #[test]
    fn does_not_hide_a_short_token() {
        let offline = Redactor::new(vec!["0".to_owned()], None, DATA);

        assert_eq!(
            offline.redact("Loaded 0 of 100 chunks"),
            "Loaded 0 of 100 chunks"
        );
    }

    #[test]
    fn hides_the_folder_of_the_user_outside_the_data_folder() {
        assert_eq!(
            redactor().redact("Saved to C:\\Users\\Ana\\Pictures\\a.png"),
            "Saved to <home>\\Pictures\\a.png"
        );
    }

    #[test]
    fn keeps_paths_inside_the_data_folder() {
        let line = "Loading C:\\Users\\Ana\\AppData\\Roaming\\Infernales\\shared\\a.jar";

        assert_eq!(redactor().redact(line), line);
    }

    #[test]
    fn handles_both_slashes_and_any_case() {
        assert_eq!(
            redactor().redact("c:/users/ana/Desktop and C:\\USERS\\ANA\\x"),
            "<home>/Desktop and <home>\\x"
        );
        let line = "c:/users/ana/appdata/roaming/infernales/x";
        assert_eq!(redactor().redact(line), line);
    }

    #[test]
    fn hides_the_home_folder_next_to_a_data_folder_path_on_the_same_line() {
        assert_eq!(
            redactor().redact(
                "C:\\Users\\Ana\\AppData\\Roaming\\Infernales\\a copied from C:\\Users\\Ana\\Desktop\\a"
            ),
            "C:\\Users\\Ana\\AppData\\Roaming\\Infernales\\a copied from <home>\\Desktop\\a"
        );
    }

    #[test]
    fn leaves_other_lines_alone_and_ignores_text_that_is_not_ascii() {
        let line = "Año nuevo: ñandú 🎮 en C:\\Windows";

        assert_eq!(redactor().redact(line), line);
        assert_eq!(redactor().redact("🎮C:\\Users\\Ana"), "🎮<home>");
    }

    #[test]
    fn works_without_a_home_folder() {
        let redactor = Redactor::new(Vec::new(), None, "/data");

        assert_eq!(redactor.redact("/home/ana/x"), "/home/ana/x");
    }

    #[test]
    fn matches_unix_paths() {
        let redactor = Redactor::new(
            Vec::new(),
            Some("/home/ana"),
            "/home/ana/.local/share/infernales",
        );

        assert_eq!(
            redactor.redact("/home/ana/Documents/x /home/ana/.local/share/infernales/y"),
            "<home>/Documents/x /home/ana/.local/share/infernales/y"
        );
    }
}
