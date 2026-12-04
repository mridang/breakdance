//! What the HTML input cannot give for a symbol, recorded in `ext["html_omits"]`.

use crate::model::{Kind, Origin, Symbol, TypeRef};

/// The things this input cannot give for one symbol (see `adapt_html`).
pub(crate) struct Omits(Vec<&'static str>);

impl Omits {
    /// What this input cannot give for the symbol, given whether the input has a constants page.
    pub(crate) fn of(s: &Symbol, has_constants: bool) -> Self {
        let mut out = vec!["internal_tags", "undocumented_annotations"];
        if matches!(s.kind, Kind::Method | Kind::Constructor) {
            out.push("synchronized_native");
        }
        if matches!(s.kind, Kind::Method | Kind::Constructor)
            && s.signature.as_ref().is_some_and(|g| !g.params.is_empty())
        {
            out.push("param_annotations");
        }
        if s.kind == Kind::Enum {
            out.push("enum_sealed");
        }
        if s.kind == Kind::Field
            && !has_constants
            && s.modifiers.iter().any(|m| m == "static")
            && s.modifiers.iter().any(|m| m == "final")
        {
            out.push("constant_values");
        }
        if Self::refers_to_unknown(s) {
            out.push("unlinked_type");
        }
        Self(out)
    }

    /// The omitted things, by their names.
    pub(crate) fn names(&self) -> &[&'static str] {
        &self.0
    }

    /// Whether a type the symbol names is printed by its simple name, so its package is unknown.
    fn refers_to_unknown(s: &Symbol) -> bool {
        fn unknown(t: &TypeRef) -> bool {
            t.origin == Origin::Unknown || t.args.iter().any(unknown)
        }
        let mut refs: Vec<&TypeRef> = Vec::new();
        if let Some(t) = &s.ty {
            refs.push(t);
        }
        if let Some(g) = &s.signature {
            refs.extend(g.params.iter().filter_map(|p| p.ty.as_ref()));
            refs.extend(g.returns.iter());
            refs.extend(g.throws.iter());
        }
        refs.extend(s.supertypes.iter().map(|st| &st.ty));
        refs.into_iter().any(unknown)
    }
}
