//! How a PHP parameter is passed.

use crate::ir::rules::core::param::Param;

/// Which positions of a parameter list a caller must pass.
pub(crate) trait Required {
    /// Whether a caller must pass the parameter at `at`. It must when it has no default and is not
    /// variadic. It must too when it has a default and a required parameter follows it, since PHP
    /// ignores the default then and the parameter is required all the same.
    fn must_pass(&self, at: usize) -> bool;
}

impl Required for [Param] {
    fn must_pass(&self, at: usize) -> bool {
        self.get(at)
            .is_some_and(|p| p.is_required() || self[at + 1..].iter().any(Passing::is_required))
    }
}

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

/// The unit tests of this module.
#[cfg(test)]
#[path = "param.test.rs"]
mod tests;
