//! File names of mods that are safe to create on disk.
//!
//! A mod source tells us the name of each file, and a name from remote data can be anything:
//! a path (`..\..\Startup\a.jar`), a reserved Windows device (`con.jar`), a name that
//! another mod already uses. [`ModFileName`] is the only way a name becomes a file of the
//! `mods` folder: it is a single `.jar` segment, validated by [`RelativePath`].

use std::fmt;

use crate::relative_path::RelativePath;

/// The only extension a mod file can have.
const EXTENSION: &str = ".jar";
/// Longest name kept, extension included. Longer ones are shortened, never refused.
const MAX_LEN: usize = 100;
/// Names Windows reserves for devices, whatever their extension.
const RESERVED: [&str; 22] = [
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
    "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

/// A name that cannot become a mod file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum InvalidModFileName {
    /// The name does not end in `.jar`: a mod is a jar, and nothing else is installed.
    #[error("a mod file must be a .jar")]
    NotAJar,
    /// Nothing is left of the name once the unsafe parts are removed.
    #[error("the file name has no usable characters")]
    Empty,
}

/// The name of a file in the `mods` folder: a single segment, ending in `.jar`, without path
/// separators, `..`, control characters or reserved Windows names.
///
/// [`ModFileName::sanitize`] *repairs* what it can (a character that is not allowed becomes
/// `_`) and refuses only what is not a jar at all.
///
/// # Examples
///
/// ```
/// use launcher_domain::mods::ModFileName;
///
/// let name = ModFileName::sanitize("iris-1.7.6+mc1.20.1.jar").unwrap();
/// assert_eq!(name.as_str(), "iris-1.7.6+mc1.20.1.jar");
///
/// // A path becomes a plain name: the folder part is dropped.
/// assert_eq!(ModFileName::sanitize("..\\..\\evil.jar").unwrap().as_str(), "evil.jar");
/// assert!(ModFileName::sanitize("payload.exe").is_err());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ModFileName(RelativePath);

impl ModFileName {
    /// Turns the name a mod source published into a safe one.
    ///
    /// # Errors
    /// Returns [`InvalidModFileName`] when it is not a `.jar` or nothing usable is left.
    pub fn sanitize(published: &str) -> Result<Self, InvalidModFileName> {
        // Only the last segment of whatever path was published counts.
        let last = published
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or(published)
            .trim();
        let stem_length = last
            .to_ascii_lowercase()
            .strip_suffix(EXTENSION)
            .map(str::len)
            .ok_or(InvalidModFileName::NotAJar)?;
        // Lowercasing ASCII keeps every byte position, and the suffix is ASCII, so this
        // is a character boundary.
        let stem: String = last
            .get(..stem_length)
            .ok_or(InvalidModFileName::NotAJar)?
            .chars()
            .map(|c| if is_allowed(c) { c } else { '_' })
            .collect();
        let stem = stem.trim_matches(['.', ' ', '_']);
        if stem.is_empty() {
            return Err(InvalidModFileName::Empty);
        }
        Self::assemble(stem)
    }

    fn assemble(stem: &str) -> Result<Self, InvalidModFileName> {
        let room = MAX_LEN - EXTENSION.len();
        let mut stem: String = stem.chars().take(room).collect();
        let first_word = stem
            .split('.')
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        if RESERVED.contains(&first_word.as_str()) {
            stem.insert(0, '_');
        }
        // `RelativePath` has the last word on what a safe single segment is.
        RelativePath::parse_segment(&format!("{stem}{EXTENSION}"))
            .map(Self)
            .map_err(|_| InvalidModFileName::Empty)
    }

    /// The same name with `-2`, `-3`… before the extension until `taken` does not hold it.
    /// Windows and macOS compare names ignoring letter case, so does this.
    #[must_use]
    pub fn made_unique(self, taken: &[ModFileName]) -> Self {
        let is_taken = |name: &Self| {
            taken
                .iter()
                .any(|other| other.as_str().eq_ignore_ascii_case(name.as_str()))
        };
        if !is_taken(&self) {
            return self;
        }
        let stem = self.as_str().trim_end_matches(EXTENSION).to_owned();
        (2..)
            .map(|number| {
                let suffix = format!("-{number}");
                let room = MAX_LEN - EXTENSION.len() - suffix.len();
                let short: String = stem.chars().take(room).collect();
                Self::assemble(&format!("{short}{suffix}"))
            })
            .find_map(|candidate| candidate.ok().filter(|name| !is_taken(name)))
            .unwrap_or(self)
    }

    /// The validated name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    /// The name as a path segment, to join to the `mods` folder.
    #[must_use]
    pub fn as_path(&self) -> &RelativePath {
        &self.0
    }

    /// Reads a name that was written by this launcher (`mods.json`), accepting only what
    /// [`ModFileName::sanitize`] would have produced.
    ///
    /// # Errors
    /// Returns [`InvalidModFileName`] when the name is not already in its safe form.
    pub fn from_stored(stored: &str) -> Result<Self, InvalidModFileName> {
        let name = Self::sanitize(stored)?;
        if name.as_str() == stored {
            Ok(name)
        } else {
            Err(InvalidModFileName::Empty)
        }
    }
}

fn is_allowed(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+' | '(' | ')' | ' ' | '@')
}

impl fmt::Display for ModFileName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clean(raw: &str) -> String {
        ModFileName::sanitize(raw).unwrap().to_string()
    }

    #[test]
    fn keeps_a_normal_modrinth_name() {
        assert_eq!(
            clean("sodium-fabric-0.5.13+mc1.20.1.jar"),
            "sodium-fabric-0.5.13+mc1.20.1.jar"
        );
    }

    #[test]
    fn drops_any_folder_part() {
        assert_eq!(clean("../../mods/a.jar"), "a.jar");
        assert_eq!(clean(r"C:\Windows\System32\a.jar"), "a.jar");
        assert_eq!(clean("/etc/a.jar"), "a.jar");
    }

    #[test]
    fn replaces_characters_that_are_not_allowed() {
        assert_eq!(clean("a:b*c?.jar"), "a_b_c.jar");
        assert_eq!(clean("a\u{0}b\u{202e}c.jar"), "a_b_c.jar");
        assert_eq!(clean("mod é x.jar"), "mod _ x.jar");
        assert_eq!(clean("mod é.jar"), "mod.jar");
    }

    #[test]
    fn refuses_what_is_not_a_jar() {
        for raw in ["a.zip", "a.jar.exe", "a", "a.jarx", ".exe", ""] {
            assert_eq!(
                ModFileName::sanitize(raw),
                Err(InvalidModFileName::NotAJar),
                "{raw}"
            );
        }
    }

    #[test]
    fn normalises_the_extension_to_lowercase() {
        assert_eq!(clean("Mod.JAR"), "Mod.jar");
    }

    #[test]
    fn refuses_a_name_with_nothing_usable() {
        for raw in [".jar", "...jar", "___.jar", "  .jar", "/.jar"] {
            assert_eq!(
                ModFileName::sanitize(raw),
                Err(InvalidModFileName::Empty),
                "{raw}"
            );
        }
    }

    #[test]
    fn avoids_the_names_windows_reserves() {
        assert_eq!(clean("con.jar"), "_con.jar");
        assert_eq!(clean("NUL.jar"), "_NUL.jar");
        assert_eq!(clean("com1.v2.jar"), "_com1.v2.jar");
        assert_eq!(clean("console.jar"), "console.jar");
    }

    #[test]
    fn strips_dots_and_spaces_that_windows_would_remove() {
        assert_eq!(clean(" a. .jar"), "a.jar");
        assert_eq!(clean("a..jar"), "a.jar");
    }

    #[test]
    fn shortens_a_very_long_name() {
        let name = clean(&format!("{}.jar", "a".repeat(300)));
        assert_eq!(name.len(), MAX_LEN);
        assert_eq!(name.rsplit('.').next(), Some("jar"));
    }

    #[test]
    fn every_result_is_a_valid_single_segment() {
        for raw in [
            "a..b.jar",
            "a/b/c.jar",
            "%2e%2e.jar",
            "~a.jar",
            "a|b.jar",
            "CON.JAR",
        ] {
            let name = ModFileName::sanitize(raw).unwrap();
            assert!(RelativePath::parse_segment(name.as_str()).is_ok(), "{raw}");
            assert_eq!(name.as_path().as_str(), name.as_str());
        }
    }

    #[test]
    fn resolves_collisions_ignoring_letter_case() {
        let taken = [
            ModFileName::sanitize("sodium.jar").unwrap(),
            ModFileName::sanitize("sodium-2.jar").unwrap(),
        ];
        let name = ModFileName::sanitize("Sodium.jar").unwrap();
        assert_eq!(name.made_unique(&taken).as_str(), "Sodium-3.jar");
        let free = ModFileName::sanitize("lithium.jar").unwrap();
        assert_eq!(free.made_unique(&taken).as_str(), "lithium.jar");
    }

    #[test]
    fn a_collision_never_exceeds_the_length_limit() {
        let long = ModFileName::sanitize(&format!("{}.jar", "a".repeat(300))).unwrap();
        let unique = long.clone().made_unique(&[long]);
        assert!(unique.as_str().len() <= MAX_LEN);
        assert_eq!(unique.as_str().rsplit('-').next(), Some("2.jar"));
    }

    #[test]
    fn reads_back_only_names_in_their_safe_form() {
        assert!(ModFileName::from_stored("sodium.jar").is_ok());
        assert!(ModFileName::from_stored("../sodium.jar").is_err());
        assert!(ModFileName::from_stored("con.jar").is_err());
        assert!(ModFileName::from_stored("a:b.jar").is_err());
    }
}
