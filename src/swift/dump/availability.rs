//! One availability entry of a symbol: the platform, the version it arrived in, and whether the
//! page marks it unconditionally deprecated.

/// A platform and the version a symbol was introduced in.
#[derive(Clone)]
pub(crate) struct Availability {
    /// The platform name, such as `macOS`, or `*` for every platform.
    pub(crate) domain: String,
    /// The version the symbol arrived in on the platform, when the page gives one.
    pub(crate) introduced: Option<Version>,
    /// Whether the page shows the symbol as deprecated on every platform.
    pub(crate) unconditionally_deprecated: bool,
}

/// A major and minor version.
#[derive(Clone, Copy)]
pub(crate) struct Version {
    pub(crate) major: u64,
    pub(crate) minor: u64,
}
