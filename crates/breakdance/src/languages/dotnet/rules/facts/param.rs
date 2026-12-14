//! How a .NET parameter is passed.

use crate::ir::rules::core::param::Param;

/// The .NET facts of a parameter: whether it is passed by reference.
pub(crate) trait Passing {
    /// Whether the parameter is passed by reference, with `ref` or `out`.
    fn is_by_ref(&self) -> bool;

    /// Whether the parameter's kind differs from `other`'s and neither is passed by reference:
    /// a change between a value and a variadic form.
    fn changed_kind_by_value(&self, other: &Param) -> bool;

    /// Whether the parameter's kind differs from `other`'s and one of them is passed by
    /// reference.
    fn changed_passing(&self, other: &Param) -> bool;

    /// The way the parameter is passed, as a finding words it.
    fn passing_word(&self) -> &'static str;
}

impl Passing for Param {
    fn is_by_ref(&self) -> bool {
        matches!(self.kind(), "by_ref" | "out")
    }

    fn changed_kind_by_value(&self, other: &Param) -> bool {
        self.kind() != other.kind() && !self.is_by_ref() && !other.is_by_ref()
    }

    fn changed_passing(&self, other: &Param) -> bool {
        self.kind() != other.kind() && (self.is_by_ref() || other.is_by_ref())
    }

    fn passing_word(&self) -> &'static str {
        match self.kind() {
            "by_ref" => "by reference",
            "out" => "out",
            "variadic" => "params",
            _ => "by value",
        }
    }
}
