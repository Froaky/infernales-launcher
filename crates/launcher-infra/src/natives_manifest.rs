//! The record an unpacked natives folder keeps of what it holds.
//!
//! A running game keeps files of its natives folder open (and loads more into it, such as the
//! `jna*.dll` of the modern versions), and Windows refuses to delete a folder in that state
//! after removing part of it. So a launch must not rebuild a folder that is already right: the
//! record lists the archives it came from and every unpacked file with its size, which is enough
//! to tell "complete" from "damaged or for other archives".

use std::fmt::Write as _;
use std::path::Path;

use launcher_domain::launch::NativeArchive;
use launcher_domain::relative_path::RelativePath;

use crate::files::resolve;

/// Name of the record inside the natives folder.
pub(crate) const FILE_NAME: &str = ".infernales-natives";
/// The record is a few lines; anything bigger was not written by this launcher.
const SIZE_LIMIT: u64 = 1024 * 1024;

/// What an unpacked natives folder must contain.
#[derive(Debug)]
pub(crate) struct Manifest {
    /// Which archives (and exclusions) the folder is made from.
    fingerprint: String,
    /// Every unpacked file, relative to the natives folder, with its size.
    files: Vec<(String, u64)>,
}

impl Manifest {
    /// An empty record for unpacking `archives`.
    pub(crate) fn new(archives: &[NativeArchive]) -> Self {
        let fingerprint = archives
            .iter()
            .map(|archive| format!("{}|{}", archive.path, archive.excludes.join(",")))
            .collect::<Vec<_>>()
            .join(";");
        Self {
            fingerprint,
            files: Vec::new(),
        }
    }

    /// Notes a file that was unpacked.
    pub(crate) fn record(&mut self, path: &RelativePath, size: u64) {
        self.files.push((path.to_string(), size));
    }

    /// The text to save as [`FILE_NAME`]: the fingerprint, then `size<TAB>path` per file.
    pub(crate) fn render(&self) -> String {
        let mut text = format!("{}\n", self.fingerprint);
        for (path, size) in &self.files {
            let _ = writeln!(text, "{size}\t{path}");
        }
        text
    }

    /// Whether `folder` was unpacked from the same archives and still has every file with its
    /// size. Anything unreadable counts as "no": the folder is unpacked again.
    pub(crate) fn is_intact_in(&self, folder: &Path) -> bool {
        let record = folder.join(FILE_NAME);
        let Ok(metadata) = std::fs::metadata(&record) else {
            return false;
        };
        if metadata.len() > SIZE_LIMIT {
            return false;
        }
        let Ok(text) = std::fs::read_to_string(&record) else {
            return false;
        };
        let mut lines = text.lines();
        if lines.next() != Some(self.fingerprint.as_str()) {
            return false;
        }
        lines.all(|line| has_file_of_size(folder, line))
    }
}

/// Checks one `size<TAB>path` line against the folder.
fn has_file_of_size(folder: &Path, line: &str) -> bool {
    let Some((size, path)) = line.split_once('\t') else {
        return false;
    };
    let (Ok(size), Ok(path)) = (size.parse::<u64>(), RelativePath::parse(path)) else {
        return false;
    };
    std::fs::metadata(resolve(folder, &path))
        .is_ok_and(|found| found.is_file() && found.len() == size)
}
