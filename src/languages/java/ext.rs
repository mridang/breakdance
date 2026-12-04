//! The `ext` entries Java symbols carry, written through the shared `Ext` builder. A type and a
//! member each build their own keys, and `Omits` adds the `html_omits` list of what the HTML input
//! cannot give for a symbol.

use super::model::{Member, MemberKind, Type};
use crate::base::convert::Ext;
use crate::model::{Kind, Origin, Symbol, TypeRef};
use std::collections::BTreeMap;

impl Type {
    /// The keys a type carries: how javadoc declared it, its modifiers, its nesting, its
    /// non-implicit superclass and its permitted subtypes.
    pub(crate) fn ext(&self) -> Ext {
        let ext = Ext::new()
            .text("java_kind", self.kind.name().to_lowercase())
            .text("kind", self.kind.name())
            .text("nesting", self.nesting.name())
            .texts(
                "modifiers",
                self.modifiers
                    .iter()
                    .map(|m| m.word().to_string())
                    .collect(),
            )
            .text_opt("superclass", self.superclass.clone());
        match self.permits.is_empty() {
            true => ext,
            false => ext.texts("permits", self.permits.clone()),
        }
    }
}

impl Member {
    /// The keys a method, constructor, field, enum constant or record component carries: its kind,
    /// modifiers, result, variadic flag, record-component flag, enum position and the annotations
    /// of its parameters.
    pub(crate) fn ext(&self, ordinal: Option<usize>) -> Ext {
        let ext = Ext::new()
            .text("kind", self.kind.name())
            .texts(
                "modifiers",
                self.modifiers
                    .iter()
                    .map(|m| m.word().to_string())
                    .collect(),
            )
            .text_opt("returnType", self.return_type.clone())
            .flag("varArgs", self.var_args)
            .flag("record_component", self.kind == MemberKind::RecordComponent);
        let ext = ordinal
            .into_iter()
            .fold(ext, |e, at| e.value("ordinal", at.into()));
        self.param_annotations().into_iter().fold(ext, |e, map| {
            e.value(
                "param_annotations",
                serde_json::to_value(map).unwrap_or_default(),
            )
        })
    }

    /// The annotations of the parameters that have any, keyed by parameter name, when there are
    /// any.
    fn param_annotations(&self) -> Option<BTreeMap<String, Vec<String>>> {
        let annotated: BTreeMap<String, Vec<String>> = self
            .parameters
            .iter()
            .filter(|p| !p.annotations.is_empty())
            .map(|p| (p.name.clone(), p.annotations.clone()))
            .collect();
        (!annotated.is_empty()).then_some(annotated)
    }
}

/// Adds the `html_omits` entry to a symbol: what the HTML input cannot give for it.
pub(crate) struct Omits {
    /// Whether the input carries a `constant-values.html` page.
    pub(crate) has_constants: bool,
}

impl Omits {
    /// The symbol with its `html_omits` entry set. The entry lists, by name, what this input
    /// cannot give: `@hidden` and `@internal` are not rendered, parameter and undocumented
    /// annotations are not printed, a static final field has no value without a constants page,
    /// and a type printed by its simple name has no package.
    pub(crate) fn apply(self, s: Symbol) -> Symbol {
        let callable = matches!(s.kind, Kind::Method | Kind::Constructor);
        let has_params = s.signature.as_ref().is_some_and(|g| !g.params.is_empty());
        let constant = s.kind == Kind::Field
            && !self.has_constants
            && s.modifiers.iter().any(|m| m == "static")
            && s.modifiers.iter().any(|m| m == "final");
        let names: Vec<&str> = ["internal_tags", "undocumented_annotations"]
            .into_iter()
            .chain(callable.then_some("synchronized_native"))
            .chain((callable && has_params).then_some("param_annotations"))
            .chain((s.kind == Kind::Enum).then_some("enum_sealed"))
            .chain(constant.then_some("constant_values"))
            .chain(Self::refers_to_unknown(&s).then_some("unlinked_type"))
            .collect();
        Ext::new()
            .texts("html_omits", names.into_iter().map(String::from).collect())
            .apply(s)
    }

    /// Whether a type the symbol names is printed by its simple name, so its package is unknown.
    fn refers_to_unknown(s: &Symbol) -> bool {
        s.ty.iter()
            .chain(s.signature.iter().flat_map(|g| {
                g.params
                    .iter()
                    .filter_map(|p| p.ty.as_ref())
                    .chain(g.returns.iter())
                    .chain(g.throws.iter())
            }))
            .chain(s.supertypes.iter().map(|st| &st.ty))
            .any(Self::unknown)
    }

    /// Whether the type, or one of its arguments, has an unknown origin.
    fn unknown(t: &TypeRef) -> bool {
        t.origin == Origin::Unknown || t.args.iter().any(Self::unknown)
    }
}

#[cfg(test)]
#[path = "ext.test.rs"]
mod tests;
