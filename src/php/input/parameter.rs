//! One parameter of a method or function.

use super::Ty;

/// One parameter of a method or function. `default` is the default as PHP source text.
pub(crate) struct Parameter {
    pub(crate) name: String,
    pub(crate) position: Option<u64>,
    pub(crate) ty: Option<Ty>,
    pub(crate) optional: bool,
    pub(crate) variadic: bool,
    pub(crate) by_ref: bool,
    pub(crate) default: Option<String>,
}
