//! Paths of the machine that runs the game, written as the text the command receives.

use crate::relative_path::RelativePath;
use crate::version::rules::OsName;

/// An absolute path on the machine that runs the game, as text.
///
/// The domain does no I/O, so it cannot hold an operating system path. The composition root
/// resolves the data and game folders and wraps them here; every other path of the command is
/// one of them joined with a sanitised [`RelativePath`].
///
/// # Examples
///
/// ```
/// use launcher_domain::launch::HostPath;
/// use launcher_domain::relative_path::RelativePath;
/// use launcher_domain::version::rules::OsName;
///
/// let data = HostPath::new(r"C:\Games\Infernales\", &OsName::Windows);
/// let jar = RelativePath::parse("shared/versions/1.20.1/1.20.1.jar").unwrap();
/// assert_eq!(
///     data.join(&jar).as_str(),
///     r"C:\Games\Infernales\shared\versions\1.20.1\1.20.1.jar"
/// );
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostPath {
    text: String,
    separator: char,
}

impl HostPath {
    /// Wraps `text`, a path the composition root resolved, for a machine running `os`.
    /// Trailing separators are dropped, unless the path is only a separator.
    #[must_use]
    pub fn new(text: impl Into<String>, os: &OsName) -> Self {
        let text: String = text.into();
        let trimmed = text.trim_end_matches(['/', '\\']);
        let text = if trimmed.is_empty() {
            text
        } else {
            trimmed.to_owned()
        };
        Self {
            text,
            separator: path_separator(os),
        }
    }

    /// This path followed by `path`, with the separator of the system.
    #[must_use]
    pub fn join(&self, path: &RelativePath) -> Self {
        let mut text = self.text.clone();
        for segment in path.as_str().split('/') {
            if !text.ends_with(self.separator) {
                text.push(self.separator);
            }
            text.push_str(segment);
        }
        Self {
            text,
            separator: self.separator,
        }
    }

    /// The path as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }
}

/// The folder separator of `os`.
#[must_use]
pub fn path_separator(os: &OsName) -> char {
    match os {
        OsName::Windows => '\\',
        _ => '/',
    }
}

/// The separator between the entries of a Java classpath on `os`.
#[must_use]
pub fn classpath_separator(os: &OsName) -> char {
    match os {
        OsName::Windows => ';',
        _ => ':',
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn relative(raw: &str) -> RelativePath {
        RelativePath::parse(raw).unwrap()
    }

    #[test]
    fn joins_with_the_separator_of_each_system() {
        let linux = HostPath::new("/home/steve/.local/share/infernales", &OsName::Linux);
        assert_eq!(
            linux.join(&relative("shared/libraries/a.jar")).as_str(),
            "/home/steve/.local/share/infernales/shared/libraries/a.jar"
        );
        let windows = HostPath::new(r"D:\data", &OsName::Windows);
        assert_eq!(windows.join(&relative("a/b")).as_str(), r"D:\data\a\b");
    }

    #[test]
    fn drops_trailing_separators_but_keeps_the_root() {
        assert_eq!(HostPath::new("/data/", &OsName::Linux).as_str(), "/data");
        let root = HostPath::new("/", &OsName::Linux);
        assert_eq!(root.join(&relative("a")).as_str(), "/a");
    }

    #[test]
    fn separates_classpath_entries_as_java_expects() {
        assert_eq!(classpath_separator(&OsName::Windows), ';');
        assert_eq!(classpath_separator(&OsName::Linux), ':');
        assert_eq!(classpath_separator(&OsName::MacOs), ':');
    }
}
