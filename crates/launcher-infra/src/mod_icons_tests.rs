use super::*;
use crate::testing::{FakeReply, FakeTransport, TempDir};

const URL: &str = "https://cdn.modrinth.com/data/AANobbMI/295862f4_96.webp";
const WEBP: &[u8] = b"RIFF\x10\0\0\0WEBPVP8 data";
const PNG: &[u8] = b"\x89PNG\r\n\x1a\nimage";

fn project() -> ProjectId {
    ProjectId::parse("AANobbMI").unwrap()
}

fn icons(transport: FakeTransport, dir: &TempDir) -> DiskModIcons<FakeTransport> {
    DiskModIcons::with_transport(transport, AllowedHosts::official(), dir.path())
}

#[tokio::test]
async fn downloads_an_icon_keeps_it_on_disk_and_serves_it_from_there() {
    let dir = TempDir::new();
    let transport = FakeTransport::new().serve(URL, WEBP);
    let icons = icons(transport, &dir);
    assert_eq!(icons.cached(&project()), Ok(None));

    let image = icons.fetch(&project(), URL).await.unwrap();

    assert_eq!(image.kind, ImageKind::Webp);
    assert_eq!(image.bytes, WEBP);
    assert_eq!(dir.files(), ["cache/mod-icons/AANobbMI.webp"]);
    assert_eq!(icons.cached(&project()), Ok(Some(image)));
}

#[tokio::test]
async fn decides_the_kind_from_the_bytes_not_from_the_address() {
    let dir = TempDir::new();
    let icons = icons(FakeTransport::new().serve(URL, PNG), &dir);

    let image = icons.fetch(&project(), URL).await.unwrap();

    assert_eq!(image.kind, ImageKind::Png);
    assert_eq!(dir.files(), ["cache/mod-icons/AANobbMI.png"]);
}

#[tokio::test]
async fn refuses_anything_that_is_not_an_image_and_keeps_nothing() {
    for body in [
        &b"<svg xmlns='http://www.w3.org/2000/svg'><script/></svg>"[..],
        b"MZ\x90\0",
        b"",
    ] {
        let dir = TempDir::new();
        let icons = icons(FakeTransport::new().serve(URL, body), &dir);

        let result = icons.fetch(&project(), URL).await;

        assert_eq!(result, Err(IconError::NotAnImage), "{body:?}");
        assert_eq!(dir.files(), Vec::<String>::new());
    }
}

#[tokio::test]
async fn refuses_an_icon_larger_than_the_limit() {
    let dir = TempDir::new();
    let transport =
        FakeTransport::new().reply(URL, FakeReply::generated(MAX_ICON_BYTES as u64 + 1));

    let result = icons(transport, &dir).fetch(&project(), URL).await;

    assert_eq!(result, Err(IconError::TooLarge));
    assert_eq!(dir.files(), Vec::<String>::new());
}

#[tokio::test]
async fn only_the_cdn_of_modrinth_is_a_source_of_icons() {
    let dir = TempDir::new();
    let transport = FakeTransport::new()
        .serve("https://evil.example/icon.png", PNG)
        .serve("https://piston-meta.mojang.com/icon.png", PNG)
        .serve("https://api.modrinth.com/icon.png", PNG)
        .serve("https://cdn.modrinth.com.evil.net/icon.png", PNG)
        .serve("http://cdn.modrinth.com/icon.png", PNG);
    let icons = icons(transport, &dir);

    for url in [
        "https://evil.example/icon.png",
        "https://piston-meta.mojang.com/icon.png",
        "https://api.modrinth.com/icon.png",
        "https://cdn.modrinth.com.evil.net/icon.png",
        "http://cdn.modrinth.com/icon.png",
        "https://cdn.modrinth.com@evil.net/icon.png",
        "not a url",
    ] {
        assert_eq!(
            icons.fetch(&project(), url).await,
            Err(IconError::NotAllowed),
            "{url}"
        );
    }
    assert_eq!(icons.transport.requests(), Vec::<String>::new());
    assert_eq!(dir.files(), Vec::<String>::new());
}

#[tokio::test]
async fn a_failed_download_is_unreachable() {
    let dir = TempDir::new();
    let icons = icons(FakeTransport::new(), &dir);

    assert_eq!(
        icons.fetch(&project(), URL).await,
        Err(IconError::Unreachable)
    );
}

#[test]
fn a_cached_file_that_is_not_the_image_it_claims_to_be_is_ignored() {
    let dir = TempDir::new();
    let folder = dir.path().join("cache/mod-icons");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("AANobbMI.png"), b"<svg>not a png</svg>").unwrap();
    let icons = icons(FakeTransport::new(), &dir);

    assert_eq!(icons.cached(&project()), Ok(None));
}
