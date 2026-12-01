//! The `options.txt` of an instance: `<data>/instances/<id>/game/options.txt`.
//!
//! The file is the game's: one `key:value` per line, with many more keys than tuning knows.
//! This adapter changes only the lines it is asked to and keeps everything else byte for byte:
//! the other keys in their order, the kind of line break the file uses (the game writes CRLF on
//! Windows) and a byte order mark if the file has one. A key the file does not have is added at
//! the end. A file that is not UTF-8 text, or is larger than any real options file, is refused
//! and left untouched.

use std::io::Read;
use std::path::{Path, PathBuf};

use launcher_app::ports::{GameOptionsError, GameOptionsStore};
use launcher_domain::install::layout;
use launcher_domain::instance::InstanceId;
use launcher_domain::tuning::{GameOptions, OptionChange};

use crate::files::resolve;
use crate::versioned_json::write_atomically;

/// A real `options.txt` is a few kilobytes; anything beyond this is not one.
const MAX_OPTIONS_BYTES: u64 = 1024 * 1024;
/// The mark some editors put at the start of a UTF-8 file.
const BYTE_ORDER_MARK: &str = "\u{feff}";
const WINDOWS_LINE_BREAK: &str = "\r\n";
const UNIX_LINE_BREAK: &str = "\n";

/// [`GameOptionsStore`] over the game folders of the data folder.
#[derive(Debug, Clone)]
pub struct FileGameOptionsStore {
    root: PathBuf,
}

impl FileGameOptionsStore {
    /// A store under the data folder `root`.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    fn path(&self, instance: &InstanceId) -> Result<PathBuf, GameOptionsError> {
        let relative = layout::instance_options_file(instance.as_str())
            .map_err(|_| GameOptionsError::Storage)?;
        Ok(resolve(&self.root, &relative))
    }
}

impl GameOptionsStore for FileGameOptionsStore {
    fn read(&self, instance: &InstanceId) -> Result<Option<GameOptions>, GameOptionsError> {
        Ok(read_text(&self.path(instance)?)?.map(|text| parse_options(&text)))
    }

    fn update(
        &self,
        instance: &InstanceId,
        changes: &[OptionChange],
    ) -> Result<(), GameOptionsError> {
        let path = self.path(instance)?;
        let text = read_text(&path)?.unwrap_or_default();
        let edited = edit_options(&text, changes);
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder).map_err(|_| GameOptionsError::Storage)?;
        }
        write_atomically(&path, edited.as_bytes()).map_err(|_| GameOptionsError::Storage)
    }
}

/// The text of `path`, `None` when there is no file.
fn read_text(path: &Path) -> Result<Option<String>, GameOptionsError> {
    let file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(GameOptionsError::Storage),
    };
    let mut bytes = Vec::new();
    file.take(MAX_OPTIONS_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| GameOptionsError::Storage)?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_OPTIONS_BYTES {
        return Err(GameOptionsError::Unreadable);
    }
    String::from_utf8(bytes)
        .map(Some)
        .map_err(|_| GameOptionsError::Unreadable)
}

/// The values tuning cares about in `text`.
fn parse_options(text: &str) -> GameOptions {
    let text = text.strip_prefix(BYTE_ORDER_MARK).unwrap_or(text);
    GameOptions::from_pairs(text.lines().filter_map(|line| line.split_once(':')))
}

/// `text` with each of `changes` set: the value of an existing line is replaced, a missing key
/// is added at the end, and every other byte is kept.
fn edit_options(text: &str, changes: &[OptionChange]) -> String {
    let line_break = if text.contains(WINDOWS_LINE_BREAK) {
        WINDOWS_LINE_BREAK
    } else {
        UNIX_LINE_BREAK
    };
    let mut lines: Vec<String> = text
        .split(UNIX_LINE_BREAK)
        .map(|line| line.strip_suffix('\r').unwrap_or(line).to_owned())
        .collect();
    // `split` leaves an empty last piece when the text ends with a line break; it is put back
    // when joining, so it is not a line to add after.
    let ends_with_line_break = lines.last().is_some_and(String::is_empty);
    if ends_with_line_break {
        lines.pop();
    }
    for change in changes {
        set_line(&mut lines, change);
    }
    let mut edited = lines.join(line_break);
    if ends_with_line_break || text.is_empty() {
        edited.push_str(line_break);
    }
    edited
}

/// Replaces every line of `change.key` (a key repeated in the file is kept consistent), or adds
/// one at the end when there is none. The byte order mark of the first line is kept.
fn set_line(lines: &mut Vec<String>, change: &OptionChange) {
    let key = change.key.name();
    let new_line = format!("{key}:{}", change.value);
    let mut found = false;
    for (index, line) in lines.iter_mut().enumerate() {
        let (mark, content) = if index == 0 {
            line.strip_prefix(BYTE_ORDER_MARK)
                .map_or(("", line.as_str()), |rest| (BYTE_ORDER_MARK, rest))
        } else {
            ("", line.as_str())
        };
        if content.split_once(':').is_some_and(|(name, _)| name == key) {
            *line = format!("{mark}{new_line}");
            found = true;
        }
    }
    if !found {
        lines.push(new_line);
    }
}

#[cfg(test)]
#[path = "game_options_tests.rs"]
mod tests;
