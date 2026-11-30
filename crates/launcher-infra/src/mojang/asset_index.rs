//! [`AssetIndexSource`] for Mojang's asset indexes: from the data folder when the copy there
//! is valid, otherwise from Mojang's servers, verified and kept in memory only.

use std::collections::BTreeMap;
use std::path::PathBuf;

use launcher_app::ports::{AssetIndexError, AssetIndexSource, Sha1Hasher};
use launcher_domain::install::assets::{AssetIndex, AssetLayout, AssetObject, NamedAsset};
use launcher_domain::install::plan::{ExpectedHash, PlannedFile};
use launcher_domain::integrity::Sha1Hex;
use launcher_domain::network::AllowedHosts;
use launcher_domain::relative_path::RelativePath;
use serde::Deserialize;

use super::METADATA_LIMIT;
use crate::files::resolve;
use crate::hash::RustCryptoSha1;
use crate::http::UrlError;
use crate::transport::{FetchError, HttpTransport, fetch_to_memory};

#[derive(Deserialize)]
struct AssetIndexDto {
    objects: BTreeMap<String, AssetObjectDto>,
    #[serde(default, rename = "virtual")]
    is_virtual: bool,
    #[serde(default)]
    map_to_resources: bool,
}

#[derive(Deserialize)]
struct AssetObjectDto {
    hash: String,
    size: u64,
}

/// Converts the body of an asset index. Objects are stored and fetched by hash. Names are
/// kept only for the old layouts by name (`virtual`, `map_to_resources`), and then each one
/// must be a safe relative path or the whole index is refused.
///
/// # Errors
/// Returns [`AssetIndexError::InvalidData`] when the body is not an asset index, or a name
/// of a layout by name is unsafe.
pub fn parse_asset_index(body: &[u8]) -> Result<AssetIndex, AssetIndexError> {
    let dto: AssetIndexDto =
        serde_json::from_slice(body).map_err(|_| AssetIndexError::InvalidData)?;
    let layout = match (dto.is_virtual, dto.map_to_resources) {
        (_, true) => AssetLayout::MapToResources,
        (true, false) => AssetLayout::Virtual,
        (false, false) => AssetLayout::Hashed,
    };
    let mut index = AssetIndex {
        layout,
        ..AssetIndex::default()
    };
    for (name, object) in dto.objects {
        let object = AssetObject {
            hash: Sha1Hex::parse(&object.hash).map_err(|_| AssetIndexError::InvalidData)?,
            size: object.size,
        };
        if layout != AssetLayout::Hashed {
            let name = RelativePath::parse(&name).map_err(|_| AssetIndexError::InvalidData)?;
            index.named.push(NamedAsset { name, object });
        }
        index.objects.push(object);
    }
    Ok(index)
}

/// Reads asset indexes from the data folder `root` or, failing that, from Mojang.
#[derive(Debug)]
pub struct MojangAssetIndexSource<T> {
    transport: T,
    allowed: AllowedHosts,
    root: PathBuf,
}

impl<T: HttpTransport> MojangAssetIndexSource<T> {
    /// Reads from `root`, or fetches with `transport` from `allowed` hosts.
    #[must_use]
    pub fn new(transport: T, allowed: AllowedHosts, root: impl Into<PathBuf>) -> Self {
        Self {
            transport,
            allowed,
            root: root.into(),
        }
    }

    /// The copy in the data folder, when it exists and matches `expected`.
    fn read_valid_copy(&self, file: &PlannedFile, expected: Sha1Hex) -> Option<Vec<u8>> {
        let path = resolve(&self.root, &file.destination);
        let length = std::fs::metadata(&path).ok()?.len();
        if file.size.is_some_and(|size| size != length) || length > METADATA_LIMIT as u64 {
            return None;
        }
        let body = std::fs::read(&path).ok()?;
        (RustCryptoSha1.sha1(&body) == expected).then_some(body)
    }

    async fn download(
        &self,
        file: &PlannedFile,
        expected: Sha1Hex,
    ) -> Result<Vec<u8>, AssetIndexError> {
        let body = fetch_to_memory(&self.transport, &self.allowed, &file.url, METADATA_LIMIT)
            .await
            .map_err(into_index_error)?;
        if RustCryptoSha1.sha1(&body) != expected {
            return Err(AssetIndexError::HashMismatch);
        }
        Ok(body)
    }
}

impl<T: HttpTransport> AssetIndexSource for MojangAssetIndexSource<T> {
    async fn fetch(&self, file: &PlannedFile) -> Result<AssetIndex, AssetIndexError> {
        // Mojang always publishes the hash of an asset index.
        let ExpectedHash::Published(expected) = file.hash else {
            return Err(AssetIndexError::InvalidData);
        };
        let body = match self.read_valid_copy(file, expected) {
            Some(body) => body,
            None => self.download(file, expected).await?,
        };
        parse_asset_index(&body)
    }
}

fn into_index_error(error: FetchError) -> AssetIndexError {
    match error {
        FetchError::Refused(UrlError::HostNotAllowed { host }) => {
            AssetIndexError::HostNotAllowed { host }
        }
        FetchError::Refused(_) | FetchError::TooLarge => AssetIndexError::InvalidData,
        FetchError::Transport(_) | FetchError::Status(_) => AssetIndexError::Unreachable,
    }
}

#[cfg(test)]
mod tests {
    use launcher_domain::install::plan::FileKind;
    use launcher_domain::relative_path::RelativePath;

    use super::*;
    use crate::testing::{FakeTransport, TempDir};

    const URL: &str = "https://piston-meta.mojang.com/v1/packages/x/17.json";
    const DESTINATION: &str = "shared/assets/indexes/17.json";
    const BODY: &[u8] = br#"{ "objects": {
        "minecraft/sounds/a.ogg": { "hash": "bdf48ef6b5d0d23bbb02e17d04865216179f510a", "size": 9 },
        "../../../evil": { "hash": "1111111111111111111111111111111111111111", "size": 3 }
    } }"#;

    fn file(body: &[u8]) -> PlannedFile {
        PlannedFile {
            kind: FileKind::AssetIndex,
            url: URL.to_owned(),
            destination: RelativePath::parse(DESTINATION).unwrap(),
            hash: ExpectedHash::Published(RustCryptoSha1.sha1(body)),
            size: Some(body.len() as u64),
        }
    }

    fn write_copy(dir: &TempDir, body: &[u8]) {
        let path = dir.path().join(DESTINATION);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, body).unwrap();
    }

    fn source(transport: FakeTransport, dir: &TempDir) -> MojangAssetIndexSource<FakeTransport> {
        MojangAssetIndexSource::new(transport, AllowedHosts::official(), dir.path())
    }

    #[test]
    fn keeps_hashes_and_sizes_and_drops_names() {
        let index = parse_asset_index(BODY).unwrap();

        assert_eq!(index.objects.len(), 2);
        let urls: Vec<String> = index.objects.iter().map(AssetObject::url).collect();
        assert!(
            urls.iter()
                .all(|url| url.starts_with("https://resources.download.minecraft.net/"))
        );
        assert_eq!(index.layout, AssetLayout::Hashed);
        assert_eq!(index.named, []);
    }

    #[test]
    fn keeps_the_names_of_a_virtual_index() {
        let body = br#"{ "virtual": true, "objects": {
            "sounds/a.ogg": { "hash": "bdf48ef6b5d0d23bbb02e17d04865216179f510a", "size": 9 }
        } }"#;

        let index = parse_asset_index(body).unwrap();

        assert_eq!(index.layout, AssetLayout::Virtual);
        assert_eq!(index.named.len(), 1);
        assert_eq!(index.named[0].name.as_str(), "sounds/a.ogg");
        assert_eq!(index.named[0].object, index.objects[0]);
    }

    #[test]
    fn refuses_a_virtual_index_with_an_unsafe_name() {
        let body = br#"{ "virtual": true, "objects": {
            "../../evil": { "hash": "bdf48ef6b5d0d23bbb02e17d04865216179f510a", "size": 9 }
        } }"#;
        assert_eq!(parse_asset_index(body), Err(AssetIndexError::InvalidData));
    }

    #[test]
    fn recognises_the_layout_of_versions_before_1_6() {
        let body = br#"{ "map_to_resources": true, "objects": {} }"#;
        assert_eq!(
            parse_asset_index(body).unwrap().layout,
            AssetLayout::MapToResources
        );
    }

    #[test]
    fn rejects_an_object_with_an_invalid_hash() {
        let body = br#"{ "objects": { "a": { "hash": "../x", "size": 1 } } }"#;
        assert_eq!(parse_asset_index(body), Err(AssetIndexError::InvalidData));
    }

    #[tokio::test]
    async fn reads_a_valid_copy_without_using_the_network() {
        let dir = TempDir::new();
        write_copy(&dir, BODY);
        let source = source(FakeTransport::new(), &dir);

        let index = source.fetch(&file(BODY)).await.unwrap();

        assert_eq!(index.objects.len(), 2);
        assert_eq!(source.transport.requests(), Vec::<String>::new());
    }

    #[tokio::test]
    async fn fetches_the_index_when_there_is_no_copy_and_writes_nothing() {
        let dir = TempDir::new();
        let source = source(FakeTransport::new().serve(URL, BODY), &dir);

        let index = source.fetch(&file(BODY)).await.unwrap();

        assert_eq!(index.objects.len(), 2);
        assert_eq!(dir.files(), Vec::<String>::new());
    }

    #[tokio::test]
    async fn fetches_the_index_again_when_the_copy_is_damaged() {
        let dir = TempDir::new();
        let mut damaged = BODY.to_vec();
        damaged[3] = b'X';
        write_copy(&dir, &damaged);
        let source = source(FakeTransport::new().serve(URL, BODY), &dir);

        assert!(source.fetch(&file(BODY)).await.is_ok());
        assert_eq!(source.transport.requests(), [URL]);
    }

    #[tokio::test]
    async fn rejects_a_tampered_index() {
        let dir = TempDir::new();
        let source = source(
            FakeTransport::new().serve(URL, b"{ \"objects\": {} }"),
            &dir,
        );

        assert_eq!(
            source.fetch(&file(BODY)).await,
            Err(AssetIndexError::HashMismatch)
        );
    }

    #[tokio::test]
    async fn refuses_an_index_on_a_host_that_is_not_allowed() {
        let dir = TempDir::new();
        let mut planned = file(BODY);
        planned.url = "https://evil.example/17.json".to_owned();
        let source = source(FakeTransport::new().serve(&planned.url, BODY), &dir);

        assert_eq!(
            source.fetch(&planned).await,
            Err(AssetIndexError::HostNotAllowed {
                host: "evil.example".to_owned()
            })
        );
        assert_eq!(source.transport.requests(), Vec::<String>::new());
    }
}
