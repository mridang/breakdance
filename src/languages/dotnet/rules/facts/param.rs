//! One parameter of a callable symbol, as the rules compare it.

use super::type_ref::TypeRef;

/// One parameter of a callable symbol, matched across the two sides by its name.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Param {
    /// The parameter name.
    pub(crate) name: String,
    /// Whether the parameter has a default value, so a caller may leave it out.
    pub(crate) optional: bool,
    /// The declared type.
    pub(crate) ty: TypeRef,
    /// The raw parameter kind as the snapshot spells it (`by_ref`, `out`, `variadic`, ...).
    pub(crate) kind: String,
    /// The written default value, `None` when there is none.
    pub(crate) default: Option<String>,
}

impl Param {
    /// Whether the parameter is passed by reference, with `ref` or `out`.
    pub(crate) fn is_by_ref(&self) -> bool {
        matches!(self.kind.as_str(), "by_ref" | "out")
    }

    /// Whether a caller must pass the parameter, because it has no default value.
    pub(crate) fn is_required(&self) -> bool {
        !self.optional
    }

    /// Whether the parameter's kind differs from the same parameter on the other side.
    pub(crate) fn kind_differs(&self, after: &Param) -> bool {
        self.kind != after.kind
    }

    /// Whether both sides write a default value and the two values differ.
    pub(crate) fn default_differs(&self, after: &Param) -> bool {
        matches!((&self.default, &after.default), (Some(a), Some(b)) if a != b)
    }
}
