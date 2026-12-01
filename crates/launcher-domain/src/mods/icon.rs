//! Icons of mods. The interface may only show images from itself and from `data:` addresses,
//! so the core downloads each icon, checks it really is an image and hands it over as a
//! `data:` URL (decision 0016). Nothing here fetches anything.

/// Largest icon accepted, in bytes. Modrinth caps the ones its authors upload far below it.
pub const MAX_ICON_BYTES: usize = 512 * 1024;

/// The image formats an icon may have. SVG is deliberately not one: it is a document that can
/// carry scripts and links.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageKind {
    /// PNG.
    Png,
    /// JPEG.
    Jpeg,
    /// GIF.
    Gif,
    /// `WebP`.
    Webp,
}

impl ImageKind {
    /// The format the first bytes of `bytes` announce, or `None` when it is not one of them.
    /// The type the server claims is never trusted: the content decides.
    ///
    /// # Examples
    ///
    /// ```
    /// use launcher_domain::mods::icon::ImageKind;
    ///
    /// assert_eq!(ImageKind::detect(b"\x89PNG\r\n\x1a\nrest"), Some(ImageKind::Png));
    /// assert_eq!(ImageKind::detect(b"<svg></svg>"), None);
    /// ```
    #[must_use]
    pub fn detect(bytes: &[u8]) -> Option<Self> {
        if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
            Some(Self::Png)
        } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
            Some(Self::Jpeg)
        } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
            Some(Self::Gif)
        } else if bytes.len() >= 12 && bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP" {
            Some(Self::Webp)
        } else {
            None
        }
    }

    /// The media type.
    #[must_use]
    pub fn media_type(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Gif => "image/gif",
            Self::Webp => "image/webp",
        }
    }

    /// The file extension, without the dot.
    #[must_use]
    pub fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::Gif => "gif",
            Self::Webp => "webp",
        }
    }

    /// The format that goes with `extension`, as written by [`ImageKind::extension`].
    #[must_use]
    pub fn from_extension(extension: &str) -> Option<Self> {
        [Self::Png, Self::Jpeg, Self::Gif, Self::Webp]
            .into_iter()
            .find(|kind| kind.extension() == extension)
    }
}

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// `data:<media type>;base64,<content>`, ready for an `<img src>`.
///
/// # Examples
///
/// ```
/// use launcher_domain::mods::icon::{ImageKind, data_url};
///
/// assert_eq!(data_url(ImageKind::Png, b"Man"), "data:image/png;base64,TWFu");
/// ```
#[must_use]
pub fn data_url(kind: ImageKind, bytes: &[u8]) -> String {
    let mut url = format!("data:{};base64,", kind.media_type());
    for chunk in bytes.chunks(3) {
        let [first, second, third] = [0, 1, 2].map(|at| chunk.get(at).copied());
        let group = (u32::from(first.unwrap_or(0)) << 16)
            | (u32::from(second.unwrap_or(0)) << 8)
            | u32::from(third.unwrap_or(0));
        let sextet = |shift: u32| char::from(ALPHABET[(group >> shift & 0x3f) as usize]);
        url.push(sextet(18));
        url.push(sextet(12));
        url.push(if second.is_some() { sextet(6) } else { '=' });
        url.push(if third.is_some() { sextet(0) } else { '=' });
    }
    url
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_each_format_by_its_first_bytes() {
        assert_eq!(
            ImageKind::detect(b"\x89PNG\r\n\x1a\n...."),
            Some(ImageKind::Png)
        );
        assert_eq!(
            ImageKind::detect(&[0xff, 0xd8, 0xff, 0xe0]),
            Some(ImageKind::Jpeg)
        );
        assert_eq!(ImageKind::detect(b"GIF89a...."), Some(ImageKind::Gif));
        assert_eq!(ImageKind::detect(b"GIF87a...."), Some(ImageKind::Gif));
        assert_eq!(
            ImageKind::detect(b"RIFF\x10\0\0\0WEBPVP8 "),
            Some(ImageKind::Webp)
        );
    }

    #[test]
    fn refuses_anything_else_even_if_it_looks_harmless() {
        for bytes in [
            &b"<svg xmlns='http://www.w3.org/2000/svg'/>"[..],
            b"<html><script>",
            b"MZ\x90\0",
            b"RIFF\x10\0\0\0WAVEfmt ",
            b"RIFF",
            b"",
            b"PK\x03\x04",
        ] {
            assert_eq!(ImageKind::detect(bytes), None, "{bytes:?}");
        }
    }

    #[test]
    fn encodes_base64_with_and_without_padding() {
        let encode = |bytes: &[u8]| data_url(ImageKind::Gif, bytes);
        let prefix = "data:image/gif;base64,";
        assert_eq!(encode(b""), prefix);
        assert_eq!(encode(b"M"), format!("{prefix}TQ=="));
        assert_eq!(encode(b"Ma"), format!("{prefix}TWE="));
        assert_eq!(encode(b"Man"), format!("{prefix}TWFu"));
        assert_eq!(encode(b"Many hands"), format!("{prefix}TWFueSBoYW5kcw=="));
    }

    #[test]
    fn encodes_every_byte_value() {
        // RFC 4648 section 10 vectors, plus bytes that need the last alphabet symbols.
        let all = data_url(ImageKind::Png, &[0xfb, 0xff, 0xbf]);
        assert_eq!(all, "data:image/png;base64,+/+/");
    }

    #[test]
    fn extensions_round_trip() {
        for kind in [
            ImageKind::Png,
            ImageKind::Jpeg,
            ImageKind::Gif,
            ImageKind::Webp,
        ] {
            assert_eq!(ImageKind::from_extension(kind.extension()), Some(kind));
        }
        assert_eq!(ImageKind::from_extension("svg"), None);
    }
}
