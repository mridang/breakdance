//! A major and minor version, as a platform availability gives it.

/// A major and minor version.
#[derive(Clone, Copy)]
pub(crate) struct Version {
    pub(crate) major: u64,
    pub(crate) minor: u64,
}
