//! One property, with its flags, default and docblock.

use super::Literal;

/// One property. The page does not give a native type for a property, so none is held.
pub(crate) struct Prop {
    pub(crate) name: String,
    pub(crate) visibility: String,
    pub(crate) is_static: bool,
    pub(crate) readonly: bool,
    pub(crate) has_default: bool,
    pub(crate) default: Literal,
    pub(crate) doc_comment: Option<String>,
    pub(crate) deprecated: bool,
}
