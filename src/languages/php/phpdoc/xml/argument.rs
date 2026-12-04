//! One argument of a callable: its `argument` element, read as a parameter.

use super::element::Element;
use crate::languages::php::convert::ctx::Ctx;
use crate::model::*;

/// One `argument` element of a callable.
pub(crate) struct Argument<'a> {
    element: &'a Element,
}

impl<'a> Argument<'a> {
    pub(crate) fn new(element: &'a Element) -> Self {
        Self { element }
    }

    /// The parameter: its name, its by-reference flag, its resolved type and its default.
    pub(crate) fn param(&self, ctx: &Ctx, ns: &str) -> Param {
        let default = self
            .element
            .child("default")
            .map(|d| d.trimmed_text().to_string())
            .filter(|d| !d.is_empty());
        Param {
            name: self.element.child_text("name"),
            kind: if self.element.flag("by_reference") {
                ParamKind::ByRef
            } else {
                ParamKind::Positional
            },
            ty: self
                .element
                .child("type")
                .map(|t| ctx.type_ref(t.trimmed_text(), false, ns, None)),
            optional: default.is_some(),
            default,
        }
    }
}
