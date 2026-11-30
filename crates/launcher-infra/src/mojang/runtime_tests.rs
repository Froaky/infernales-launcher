use launcher_domain::java_runtime::JavaPlatform;

use super::*;
use crate::testing::FakeTransport;

/// Excerpt of Mojang's `all.json` with its real shape (captured 2026-11-30).
const LISTING: &[u8] = br#"{
  "mac-os-arm64": { "jre-legacy": [] },
  "windows-x64": {
    "jre-legacy": [ {
      "availability": { "group": 1, "progress": 100 },
      "manifest": {
        "sha1": "03828bb8455f3cef94869286a0d941dd16933239",
        "size": 80031,
        "url": "https://piston-meta.mojang.com/v1/packages/03828bb8455f3cef94869286a0d941dd16933239/manifest.json"
      },
      "version": { "name": "8u51-cacert462b08", "released": "2025-10-06T13:49:59+00:00" }
    } ]
  }
}"#;

/// A manifest with the real shape: a folder, a file with `raw` and `lzma`, an executable and
/// a link.
const MANIFEST: &[u8] = br#"{ "files": {
  "bin": { "type": "directory" },
  "bin/java": { "type": "file", "executable": true, "downloads": {
    "lzma": { "sha1": "121e5d017acbfaed2649d57513df0a6b35dd48f3", "size": 1431, "url": "https://piston-data.mojang.com/v1/objects/121e5d017acbfaed2649d57513df0a6b35dd48f3/java" },
    "raw": { "sha1": "1909c04288dd294dd539723c0ca3289656ade95d", "size": 3244, "url": "https://piston-data.mojang.com/v1/objects/1909c04288dd294dd539723c0ca3289656ade95d/java" } } },
  "legal/java.base/LICENSE": { "type": "file", "executable": false, "downloads": {
    "raw": { "sha1": "1909c04288dd294dd539723c0ca3289656ade95d", "size": 3244, "url": "https://piston-data.mojang.com/v1/objects/1909c04288dd294dd539723c0ca3289656ade95d/LICENSE" } } },
  "legal/java.compiler/LICENSE": { "type": "link", "target": "../java.base/LICENSE" }
} }"#;

const MANIFEST_URL: &str = "https://piston-meta.mojang.com/v1/packages/m/manifest.json";

fn manifest_ref(body: &[u8]) -> Download {
    Download {
        url: MANIFEST_URL.to_owned(),
        sha1: RustCryptoSha1.sha1(body),
        size: body.len() as u64,
    }
}

fn source(transport: FakeTransport) -> MojangJavaRuntimeSource<FakeTransport> {
    MojangJavaRuntimeSource::with_transport(transport, AllowedHosts::official())
}

#[tokio::test]
async fn reads_the_listing_and_skips_platforms_without_a_release() {
    let source = source(FakeTransport::new().serve(RUNTIME_LIST_URL, LISTING));

    let listing = source.listing().await.unwrap();

    assert_eq!(listing.releases.len(), 1);
    let release = listing
        .find(
            "jre-legacy",
            &[JavaPlatform::MacOsArm64, JavaPlatform::WindowsX64],
        )
        .unwrap();
    assert_eq!(release.platform, "windows-x64");
    assert_eq!(release.manifest.size, 80031);
}

#[tokio::test]
async fn reads_a_manifest_that_matches_its_hash() {
    let source = source(FakeTransport::new().serve(MANIFEST_URL, MANIFEST));

    let manifest = source.manifest(&manifest_ref(MANIFEST)).await.unwrap();

    let paths: Vec<&str> = manifest
        .entries
        .iter()
        .map(|entry| entry.path.as_str())
        .collect();
    assert_eq!(
        paths,
        [
            "bin",
            "bin/java",
            "legal/java.base/LICENSE",
            "legal/java.compiler/LICENSE"
        ]
    );
    let RuntimeEntryKind::File {
        download,
        is_executable,
    } = &manifest.entries[1].kind
    else {
        panic!("bin/java must be a file");
    };
    assert!(is_executable);
    assert_eq!(download.size, 3244, "the raw download is used, not lzma");
    assert!(matches!(
        &manifest.entries[3].kind,
        RuntimeEntryKind::Link { resolved, .. } if resolved.as_str() == "legal/java.base/LICENSE"
    ));
}

#[tokio::test]
async fn refuses_a_manifest_that_does_not_match_its_hash_or_size() {
    let source = source(FakeTransport::new().serve(MANIFEST_URL, MANIFEST));
    let wrong_hash = Download {
        sha1: RustCryptoSha1.sha1(b"other"),
        ..manifest_ref(MANIFEST)
    };
    let wrong_size = Download {
        size: 1,
        ..manifest_ref(MANIFEST)
    };

    assert_eq!(
        source.manifest(&wrong_hash).await,
        Err(RuntimeSourceError::HashMismatch)
    );
    assert_eq!(
        source.manifest(&wrong_size).await,
        Err(RuntimeSourceError::HashMismatch)
    );
}

#[tokio::test]
async fn refuses_a_manifest_on_a_host_that_is_not_allowed() {
    let url = "https://evil.example/manifest.json";
    let transport = FakeTransport::new().serve(url, MANIFEST);
    let source = source(transport);
    let foreign = Download {
        url: url.to_owned(),
        ..manifest_ref(MANIFEST)
    };

    let result = source.manifest(&foreign).await;

    assert_eq!(
        result,
        Err(RuntimeSourceError::HostNotAllowed {
            host: "evil.example".to_owned()
        })
    );
}

#[test]
fn refuses_a_manifest_with_an_unsafe_path_or_link() {
    let unsafe_path = br#"{ "files": { "../evil": { "type": "directory" } } }"#;
    let unsafe_link =
        br#"{ "files": { "bin/java": { "type": "link", "target": "../../../usr/bin/java" } } }"#;
    for body in [unsafe_path.as_slice(), unsafe_link.as_slice()] {
        assert_eq!(
            parse_runtime_manifest(body),
            Err(RuntimeSourceError::InvalidData)
        );
    }
}

#[test]
fn refuses_unknown_entry_types() {
    let body = br#"{ "files": { "x": { "type": "device" } } }"#;
    assert_eq!(
        parse_runtime_manifest(body),
        Err(RuntimeSourceError::InvalidData)
    );
}
