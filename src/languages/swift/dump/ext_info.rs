//! The extension a member belongs to.

/// The extension a member belongs to.
#[derive(Clone)]
pub(crate) struct ExtInfo {
    /// The module the extended type lives in.
    pub(crate) module: Option<String>,
    /// The kind of the extended type.
    pub(crate) type_kind: Option<String>,
}
