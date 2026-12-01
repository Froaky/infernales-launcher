//! Icons of mods: downloaded on request from Modrinth's CDN and kept in `cache/mod-icons/`.
//!
//! The window's content policy only allows its own files and `data:` images, so it cannot load
//! an icon itself (decision 0016). Here every icon is limited three ways: only HTTPS on
//! `cdn.modrinth.com` (stricter than the list of allowed hosts, which also holds Mojang's and
//! Fabric's), at most [`MAX_ICON_BYTES`], and only PNG, JPEG, GIF or `WebP` by what the bytes
//! say (never by the type the server claims, and never SVG).

use std::path::PathBuf;

use launcher_app::ports::{IconError, IconImage, ModIcons};
use launcher_domain::install::layout;
use launcher_domain::mods::ProjectId;
use launcher_domain::mods::icon::{ImageKind, MAX_ICON_BYTES};
use launcher_domain::network::AllowedHosts;

use crate::files::resolve;
use crate::http::ensure_allowed_url;
use crate::transport::{FetchError, HttpTransport, ReqwestTransport, fetch_to_memory};
use crate::versioned_json::write_atomically;

/// The only host icons come from.
const ICON_HOST: &str = "cdn.modrinth.com";
/// The kinds of image, in the order the cache looks for them.
const KINDS: [ImageKind; 4] = [
    ImageKind::Webp,
    ImageKind::Png,
    ImageKind::Jpeg,
    ImageKind::Gif,
];

/// [`ModIcons`] over the data folder and any transport.
pub struct DiskModIcons<T = ReqwestTransport> {
    transport: T,
    allowed: AllowedHosts,
    root: PathBuf,
}

impl DiskModIcons {
    /// Icons cached under `root`, the data folder, downloaded with the shared client.
    #[must_use]
    pub fn new(client: reqwest::Client, allowed: AllowedHosts, root: impl Into<PathBuf>) -> Self {
        Self::with_transport(ReqwestTransport::new(client), allowed, root)
    }
}

impl<T: HttpTransport> DiskModIcons<T> {
    /// The adapter on top of any transport.
    #[must_use]
    pub fn with_transport(transport: T, allowed: AllowedHosts, root: impl Into<PathBuf>) -> Self {
        Self {
            transport,
            allowed,
            root: root.into(),
        }
    }

    fn file(&self, project: &ProjectId, kind: ImageKind) -> Result<PathBuf, IconError> {
        let name = format!("{project}.{}", kind.extension());
        let relative = layout::mod_icon(&name).map_err(|_| IconError::Storage)?;
        Ok(resolve(&self.root, &relative))
    }
}

impl<T: HttpTransport> ModIcons for DiskModIcons<T> {
    fn cached(&self, project: &ProjectId) -> Result<Option<IconImage>, IconError> {
        for kind in KINDS {
            let bytes = match std::fs::read(self.file(project, kind)?) {
                Ok(bytes) => bytes,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(_) => return Err(IconError::Storage),
            };
            // A cached file is checked again: it is only used if it still is that image.
            if bytes.len() <= MAX_ICON_BYTES && ImageKind::detect(&bytes) == Some(kind) {
                return Ok(Some(IconImage { kind, bytes }));
            }
        }
        Ok(None)
    }

    async fn fetch(&self, project: &ProjectId, url: &str) -> Result<IconImage, IconError> {
        let address = ensure_allowed_url(&self.allowed, url).map_err(|_| IconError::NotAllowed)?;
        if address.host_str() != Some(ICON_HOST) {
            return Err(IconError::NotAllowed);
        }
        let bytes = fetch_to_memory(
            &self.transport,
            &self.allowed,
            address.as_str(),
            MAX_ICON_BYTES,
        )
        .await
        .map_err(|error| match error {
            FetchError::Refused(_) => IconError::NotAllowed,
            FetchError::TooLarge => IconError::TooLarge,
            FetchError::Transport(_) | FetchError::Status(_) => IconError::Unreachable,
        })?;
        let kind = ImageKind::detect(&bytes).ok_or(IconError::NotAnImage)?;
        let path = self.file(project, kind)?;
        let folder = path.parent().ok_or(IconError::Storage)?;
        std::fs::create_dir_all(folder)
            .and_then(|()| write_atomically(&path, &bytes))
            .map_err(|_| IconError::Storage)?;
        Ok(IconImage { kind, bytes })
    }
}

#[cfg(test)]
#[path = "mod_icons_tests.rs"]
mod tests;
