//! A semantic version with a patch part, as a graph header gives it.

/// A semantic version with a patch part.
#[derive(Clone, Copy)]
pub(crate) struct Ver {
    pub(crate) major: u64,
    pub(crate) minor: u64,
    pub(crate) patch: u64,
}
