//! What the HTML input cannot give for a symbol, recorded in `ext["html_omits"]`.

use crate::model::{Kind, Origin, Symbol, TypeRef};

/// What this input cannot give for a symbol (see [`adapt_html`]).
pub(crate) fn omits(s: &Symbol, has_constants: bool) -> Vec<&'static str> {
    fn unknown(t: &TypeRef) -> bool {
        t.origin == Origin::Unknown || t.args.iter().any(unknown)
    }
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
    if refs.into_iter().any(unknown) {
        out.push("unlinked_type");
    }
    out
}
