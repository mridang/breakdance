//! One class constant, with its visibility, native type, value and docblock.

use super::{Literal, Ty};

/// One class constant with its native type, when the page shows one.
pub(crate) struct ClassConst {
    pub(crate) name: String,
    pub(crate) visibility: String,
    pub(crate) is_final: bool,
    pub(crate) ty: Option<Ty>,
    pub(crate) value: Literal,
    pub(crate) doc_comment: Option<String>,
    pub(crate) deprecated: bool,
}
