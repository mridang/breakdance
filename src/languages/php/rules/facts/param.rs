//! How a PHP parameter is passed.

use crate::ir::rules::core::param::Param;

/// The PHP facts of a parameter: whether it is variadic, passed by reference, or required.
pub(crate) trait Passing {
    /// Whether the parameter collects the remaining arguments, as `...$items` does.
    fn is_variadic(&self) -> bool;

    /// Whether the parameter is passed by reference, as `&$items` is.
    fn is_by_ref(&self) -> bool;

    /// Whether a caller must pass the parameter: it has no default and is not variadic.
    fn is_required(&self) -> bool;
}

impl Passing for Param {
    fn is_variadic(&self) -> bool {
        self.kind() == "variadic"
    }

    fn is_by_ref(&self) -> bool {
        self.kind() == "by_ref"
    }

    fn is_required(&self) -> bool {
        !self.is_optional() && !self.is_variadic()
    }
}
