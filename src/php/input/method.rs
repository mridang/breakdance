//! One method, or one namespace-level function.

use super::{Parameter, Ty};

/// One method, or one namespace-level function (which has no visibility, so it is empty).
pub(crate) struct Method {
    pub(crate) name: String,
    pub(crate) visibility: String,
    pub(crate) is_static: bool,
    pub(crate) is_abstract: bool,
    pub(crate) is_final: bool,
    pub(crate) return_type: Option<Ty>,
    pub(crate) parameters: Vec<Parameter>,
    pub(crate) doc_comment: Option<String>,
    pub(crate) deprecated: bool,
    pub(crate) line: Option<u64>,
}
