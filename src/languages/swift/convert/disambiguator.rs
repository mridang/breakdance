//! The parameter and return types that tell colliding symbol ids apart.

use super::callable::parse_callable;
use super::property::property_type;
use super::text::frag_text;
use crate::languages::swift::dump::Sym;

/// The parameter types and the return type, with a `static:` prefix for type members. Used only
/// to tell colliding ids apart.
pub(super) fn disambiguator(s: &Sym) -> String {
    let text = frag_text(&s.decl);
    let mut out = String::new();
    if let Some((params, tail)) = parse_callable(s, &text) {
        let tys: Vec<String> = params
            .iter()
            .map(|p| p.ty.as_ref().map(|t| t.text.clone()).unwrap_or_default())
            .collect();
        out = tys.join(",");
        if let Some(r) = tail.returns {
            out.push_str(&format!("->{}", r.text));
        }
    } else if let Some(t) = property_type(s, &text) {
        out = t;
    }
    if s.kind.identifier.contains("type.") {
        out = format!("static:{out}");
    }
    out
}
