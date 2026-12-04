//! One parameter of a callable, as its signature shows it.

use super::ParamKind;

/// A parameter: its name, how it is passed, and its type and default when the page shows them.
pub(crate) struct Param {
    pub(crate) name: String,
    pub(crate) kind: ParamKind,
    pub(crate) ty: Option<String>,
    pub(crate) default: Option<String>,
}
