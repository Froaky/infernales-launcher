//! Port: the language of the operating system.

/// Reads the language the operating system is set to.
pub trait SystemLocale: Sync {
    /// The locale tag of the system (`es-AR`, `en_US.UTF-8`…), or `None` when it is unknown.
    fn tag(&self) -> Option<String>;
}

impl<L: SystemLocale + ?Sized> SystemLocale for &L {
    fn tag(&self) -> Option<String> {
        (**self).tag()
    }
}
