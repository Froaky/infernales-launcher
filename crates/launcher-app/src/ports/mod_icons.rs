//! Port: the icons of mods, kept on disk after the first download.

use std::future::Future;

use launcher_domain::mods::ProjectId;
use launcher_domain::mods::icon::ImageKind;

/// An icon that was checked to be an image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IconImage {
    /// The kind of image, decided from its content.
    pub kind: ImageKind,
    /// The image.
    pub bytes: Vec<u8>,
}

/// Downloads icons on request and caches them on disk. The interface cannot reach any server
/// itself (its content policy only allows its own files and `data:` images), so this is the
/// only way an icon gets to the screen (decision 0016).
pub trait ModIcons: Sync {
    /// The icon of `project` if it was downloaded before.
    ///
    /// # Errors
    /// Returns [`IconError::Storage`] when the cache cannot be read.
    fn cached(&self, project: &ProjectId) -> Result<Option<IconImage>, IconError>;

    /// Downloads the icon at `url`, checks its size and that it is an image, keeps it for
    /// next time and returns it.
    ///
    /// # Errors
    /// Returns an [`IconError`] when the address is not allowed, the download fails, the file
    /// is too large or is not an image.
    fn fetch(
        &self,
        project: &ProjectId,
        url: &str,
    ) -> impl Future<Output = Result<IconImage, IconError>> + Send;
}

impl<I: ModIcons + ?Sized> ModIcons for &I {
    fn cached(&self, project: &ProjectId) -> Result<Option<IconImage>, IconError> {
        (**self).cached(project)
    }

    fn fetch(
        &self,
        project: &ProjectId,
        url: &str,
    ) -> impl Future<Output = Result<IconImage, IconError>> + Send {
        (**self).fetch(project, url)
    }
}

/// Why an icon could not be provided.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum IconError {
    /// The address is not HTTPS on an allowed host.
    #[error("the icon address is not allowed")]
    NotAllowed,
    /// The icon could not be downloaded.
    #[error("the icon could not be downloaded")]
    Unreachable,
    /// The icon is larger than the limit.
    #[error("the icon is too large")]
    TooLarge,
    /// The file is not a PNG, JPEG, GIF or `WebP` image.
    #[error("the icon is not an image")]
    NotAnImage,
    /// The cache cannot be read or written.
    #[error("the icon cache could not be read or written")]
    Storage,
}
