//! The Java runtimes Mojang publishes for the game, and where their files go.
//!
//! A version names a runtime *component* (`jre-legacy`, `java-runtime-gamma`, ...). Mojang
//! publishes each component per platform as a manifest of files, folders and links. The
//! runtime is installed under `shared/runtimes/<component>/`, shared by every instance.

mod listing;

pub use listing::{RuntimeListing, RuntimeRelease};

use crate::install::layout::{self, UnsafeName};
use crate::install::plan::{ExpectedHash, FileKind, PlannedFile};
use crate::relative_path::RelativePath;
use crate::version::details::Download;
use crate::version::rules::{Arch, Environment, OsName};

/// A platform name of Mojang's runtime list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JavaPlatform {
    /// Windows on 64-bit x86.
    WindowsX64,
    /// Windows on 64-bit ARM.
    WindowsArm64,
    /// Windows on 32-bit x86.
    WindowsX86,
    /// Linux on 64-bit x86.
    Linux,
    /// Linux on 32-bit x86.
    LinuxI386,
    /// macOS on Intel.
    MacOs,
    /// macOS on Apple silicon.
    MacOsArm64,
}

impl JavaPlatform {
    /// The platforms to look for a runtime on, best first.
    ///
    /// ARM systems fall back to the x64 runtime: Mojang publishes no `jre-legacy` for
    /// `mac-os-arm64` or `windows-arm64`, and both systems run x64 programs by emulation, as
    /// the official launcher does. An empty list means there is no runtime for this system.
    #[must_use]
    pub fn candidates(environment: &Environment) -> Vec<Self> {
        match (&environment.os, &environment.arch) {
            (OsName::Windows, Arch::X86_64) => vec![Self::WindowsX64],
            (OsName::Windows, Arch::Arm64) => vec![Self::WindowsArm64, Self::WindowsX64],
            (OsName::Windows, Arch::X86) => vec![Self::WindowsX86],
            (OsName::Linux, Arch::X86_64) => vec![Self::Linux],
            (OsName::Linux, Arch::X86) => vec![Self::LinuxI386],
            (OsName::MacOs, Arch::X86_64) => vec![Self::MacOs],
            (OsName::MacOs, Arch::Arm64) => vec![Self::MacOsArm64, Self::MacOs],
            _ => Vec::new(),
        }
    }

    /// The name Mojang uses in its runtime list.
    #[must_use]
    pub fn mojang_name(self) -> &'static str {
        match self {
            Self::WindowsX64 => "windows-x64",
            Self::WindowsArm64 => "windows-arm64",
            Self::WindowsX86 => "windows-x86",
            Self::Linux => "linux",
            Self::LinuxI386 => "linux-i386",
            Self::MacOs => "mac-os",
            Self::MacOsArm64 => "mac-os-arm64",
        }
    }
}

/// What one entry of a runtime manifest is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeEntryKind {
    /// An empty folder.
    Directory,
    /// A file to download (the uncompressed `raw` download of the manifest).
    File {
        /// Where it comes from, with its hash and size.
        download: Download,
        /// Whether it must be marked executable (on systems that have that permission).
        is_executable: bool,
    },
    /// A symbolic link to another file of the same runtime.
    Link {
        /// The target as written in the manifest, relative to the link's folder.
        target: String,
        /// The target from the runtime folder, already checked to stay inside it.
        resolved: RelativePath,
    },
}

/// One entry of a runtime manifest, at a path relative to the runtime folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeEntry {
    /// Path inside the runtime folder.
    pub path: RelativePath,
    /// What the entry is.
    pub kind: RuntimeEntryKind,
}

/// The files of one Java runtime for one platform.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RuntimeManifest {
    /// The entries, in a stable order.
    pub entries: Vec<RuntimeEntry>,
}

/// A link to create, with both paths relative to the data folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeLink {
    /// Where the link goes.
    pub path: RelativePath,
    /// The target as written in the manifest (relative to the link's folder).
    pub target: String,
    /// The file the link points to.
    pub resolved: RelativePath,
}

/// The files, folders, executables and links of a runtime, placed under the data folder.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RuntimeInstallation {
    /// Files to download.
    pub files: Vec<PlannedFile>,
    /// Empty folders to create.
    pub directories: Vec<RelativePath>,
    /// Files to mark executable once downloaded.
    pub executables: Vec<RelativePath>,
    /// Links to create once the files exist.
    pub links: Vec<RuntimeLink>,
}

impl RuntimeInstallation {
    /// Places every entry of `manifest` under `shared/runtimes/<component>/`.
    ///
    /// # Errors
    /// Returns [`UnsafeName`] when `component` is not a plain folder name.
    pub fn for_component(component: &str, manifest: &RuntimeManifest) -> Result<Self, UnsafeName> {
        let root = layout::runtime(component)?;
        let mut installation = Self::default();
        for entry in &manifest.entries {
            let path = root.join(&entry.path);
            match &entry.kind {
                RuntimeEntryKind::Directory => installation.directories.push(path),
                RuntimeEntryKind::File {
                    download,
                    is_executable,
                } => {
                    if *is_executable {
                        installation.executables.push(path.clone());
                    }
                    installation.files.push(runtime_file(download, path));
                }
                RuntimeEntryKind::Link { target, resolved } => {
                    installation.links.push(RuntimeLink {
                        path,
                        target: target.clone(),
                        resolved: root.join(resolved),
                    });
                }
            }
        }
        Ok(installation)
    }
}

fn runtime_file(download: &Download, destination: RelativePath) -> PlannedFile {
    PlannedFile {
        kind: FileKind::RuntimeFile,
        url: download.url.clone(),
        destination,
        hash: ExpectedHash::Published(download.sha1),
        size: Some(download.size),
    }
}

/// The Java program of a runtime, relative to the data folder.
///
/// It is `java.exe` on Windows, not `javaw.exe`, so the launcher can read the game's output;
/// the process adapter keeps a console window from opening.
///
/// # Errors
/// Returns [`UnsafeName`] when `component` is not a plain folder name, or when the system has
/// no known runtime layout.
pub fn java_executable(component: &str, os: &OsName) -> Result<RelativePath, UnsafeName> {
    let inside = match os {
        OsName::Windows => "bin/java.exe",
        OsName::Linux => "bin/java",
        OsName::MacOs => "jre.bundle/Contents/Home/bin/java",
        OsName::Other(name) => {
            return Err(UnsafeName { name: name.clone() });
        }
    };
    let root = layout::runtime(component)?;
    let inside = RelativePath::parse(inside).map_err(|_| UnsafeName {
        name: inside.to_owned(),
    })?;
    Ok(root.join(&inside))
}

/// A link target that leaves the runtime folder or is not a relative path.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the link target {target} leaves the runtime folder")]
pub struct UnsafeLink {
    /// The refused target.
    pub target: String,
}

/// Resolves `target`, written relative to the folder of `link`, to a path from the runtime
/// folder. Refuses absolute targets and any target that climbs above the runtime folder.
///
/// # Errors
/// Returns [`UnsafeLink`] when the target is unsafe.
pub fn resolve_link(link: &RelativePath, target: &str) -> Result<RelativePath, UnsafeLink> {
    let refuse = || UnsafeLink {
        target: target.to_owned(),
    };
    if target.starts_with('/') || target.contains(['\\', ':', '\0']) {
        return Err(refuse());
    }
    let mut segments: Vec<&str> = link.as_str().split('/').collect();
    segments.pop();
    for part in target.split('/') {
        match part {
            "." => {}
            ".." => {
                segments.pop().ok_or_else(refuse)?;
            }
            "" => return Err(refuse()),
            name => segments.push(name),
        }
    }
    RelativePath::parse(&segments.join("/")).map_err(|_| refuse())
}

#[cfg(test)]
#[path = "java_runtime_tests.rs"]
mod tests;
