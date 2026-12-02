//! Small JSON files of the data folder: atomic writes and a `schema_version` with migrations.
//!
//! Every file carries `"schema_version": N`. Reading a file of an older version runs the
//! migrations from that version up to the current one, in memory; the file is rewritten in
//! the new format the next time it is saved. A file of a newer version is never read or
//! overwritten, so going back to an older launcher does not destroy data.

use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;

use serde_json::Value;

/// Files larger than this are not a description the launcher wrote: they are refused unread.
const MAX_DOCUMENT_BYTES: u64 = 1024 * 1024;
/// Suffix of the temporary file written next to the real one.
const TEMPORARY_SUFFIX: &str = ".tmp";
const SCHEMA_FIELD: &str = "schema_version";
/// What Notepad and other Windows editors put before UTF-8 text. `serde_json` rejects it.
const UTF8_BYTE_ORDER_MARK: &[u8] = &[0xEF, 0xBB, 0xBF];

/// Turns a document of version `N` into one of version `N + 1`.
pub(crate) type Migration = fn(Value) -> Value;

/// Why a versioned document cannot be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DocumentError {
    /// There is no file.
    Missing,
    /// It is not JSON, has no valid `schema_version`, or is too large.
    Corrupt,
    /// It was written by a newer launcher.
    Newer {
        /// The version found.
        version: u32,
    },
    /// The disk refused the read.
    Storage,
}

/// Reads `path` and brings it to version `current`. `migrations[k]` turns version `k + 1`
/// into version `k + 2`, so a launcher at version `current` has `current - 1` migrations.
pub(crate) fn read_document(
    path: &Path,
    current: u32,
    migrations: &[Migration],
) -> Result<Value, DocumentError> {
    let bytes = read_small_file(path)?;
    let json = bytes.strip_prefix(UTF8_BYTE_ORDER_MARK).unwrap_or(&bytes);
    let document: Value = serde_json::from_slice(json).map_err(|_| DocumentError::Corrupt)?;
    upgrade(document, current, migrations)
}

/// Brings `document` from its `schema_version` to `current`.
pub(crate) fn upgrade(
    document: Value,
    current: u32,
    migrations: &[Migration],
) -> Result<Value, DocumentError> {
    let version = schema_version(&document).ok_or(DocumentError::Corrupt)?;
    if version > current {
        return Err(DocumentError::Newer { version });
    }
    let pending = migrations
        .get(index(version)..index(current))
        .ok_or(DocumentError::Corrupt)?;
    let mut document = document;
    for (reached, migrate) in (version + 1..).zip(pending) {
        document = migrate(document);
        if let Some(object) = document.as_object_mut() {
            object.insert(SCHEMA_FIELD.to_owned(), Value::from(reached));
        }
    }
    Ok(document)
}

fn index(version: u32) -> usize {
    usize::try_from(version.saturating_sub(1)).unwrap_or(usize::MAX)
}

/// The `schema_version` of `document`, which must be a positive integer.
pub(crate) fn schema_version(document: &Value) -> Option<u32> {
    let version = document.get(SCHEMA_FIELD)?.as_u64()?;
    u32::try_from(version).ok().filter(|version| *version > 0)
}

fn read_small_file(path: &Path) -> Result<Vec<u8>, DocumentError> {
    let file = File::open(path).map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => DocumentError::Missing,
        _ => DocumentError::Storage,
    })?;
    let mut bytes = Vec::new();
    file.take(MAX_DOCUMENT_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| DocumentError::Storage)?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_DOCUMENT_BYTES {
        return Err(DocumentError::Corrupt);
    }
    Ok(bytes)
}

/// Writes `bytes` to `path` so that a crash leaves either the old file or the new one, never
/// half of it: a temporary file next to it, flushed to disk, then renamed over it.
pub(crate) fn write_atomically(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(TEMPORARY_SUFFIX);
    let temporary = Path::new(&temporary);
    let result = write_and_sync(temporary, bytes).and_then(|()| std::fs::rename(temporary, path));
    if result.is_err() {
        // Best effort: a leftover temporary file is ignored by every reader anyway.
        let _ = std::fs::remove_file(temporary);
    }
    result
}

fn write_and_sync(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = File::create(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn to_two(mut document: Value) -> Value {
        document["added_in_two"] = json!(true);
        document
    }

    fn to_three(mut document: Value) -> Value {
        document["added_in_three"] = json!(3);
        document
    }

    #[test]
    fn reads_a_document_that_starts_with_a_utf8_byte_order_mark() {
        // Notepad and other Windows editors save UTF-8 with this prefix; the launcher never
        // writes it, but a player who edited the file by hand must not lose their choices.
        let folder = crate::testing::TempDir::new();
        let path = folder.path().join("document.json");
        std::fs::write(&path, b"\xEF\xBB\xBF{\"schema_version\": 1, \"a\": 1}").unwrap();

        assert_eq!(
            read_document(&path, 1, &[]),
            Ok(json!({ "schema_version": 1, "a": 1 }))
        );
    }

    #[test]
    fn keeps_a_current_document_as_is() {
        let document = json!({ "schema_version": 1, "a": 1 });
        assert_eq!(upgrade(document.clone(), 1, &[]), Ok(document));
    }

    #[test]
    fn runs_every_migration_from_the_found_version() {
        let migrations: [Migration; 2] = [to_two, to_three];

        let from_one = upgrade(json!({ "schema_version": 1 }), 3, &migrations).unwrap();
        let from_two = upgrade(json!({ "schema_version": 2 }), 3, &migrations).unwrap();

        assert_eq!(
            from_one,
            json!({ "schema_version": 3, "added_in_two": true, "added_in_three": 3 })
        );
        assert_eq!(
            from_two,
            json!({ "schema_version": 3, "added_in_three": 3 })
        );
    }

    #[test]
    fn refuses_a_document_from_a_newer_launcher() {
        assert_eq!(
            upgrade(json!({ "schema_version": 7 }), 1, &[]),
            Err(DocumentError::Newer { version: 7 })
        );
    }

    #[test]
    fn refuses_documents_without_a_valid_version() {
        for document in [
            json!({}),
            json!({ "schema_version": 0 }),
            json!({ "schema_version": -1 }),
            json!({ "schema_version": "1" }),
            json!({ "schema_version": 1.5 }),
            json!([1]),
        ] {
            assert_eq!(
                upgrade(document.clone(), 1, &[]),
                Err(DocumentError::Corrupt),
                "{document}"
            );
        }
    }

    #[test]
    fn refuses_a_version_without_its_migrations() {
        assert_eq!(
            upgrade(json!({ "schema_version": 1 }), 2, &[]),
            Err(DocumentError::Corrupt)
        );
    }
}
