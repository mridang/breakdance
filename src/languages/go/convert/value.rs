//! Converts a constant or variable from a dump into a value symbol.

use super::context::ConvertContext;
use super::ext::Facts;
use super::symbol::{base, vis};
use super::type_ref::type_ref;
use crate::languages::go::dump::ValueSpec;
use crate::model::*;

/// Adds a constant or variable symbol to the output, reporting unknown value kinds.
pub fn adapt_value(
    cx: &ConvertContext<'_>,
    pid: &str,
    v: &ValueSpec,
    out: &mut Vec<Symbol>,
    unresolved: &mut Vec<Unresolved>,
) {
    let id = format!("{pid}.{}", v.name);
    let kind = match v.kind.as_str() {
        "const" => Kind::Constant,
        "var" => Kind::Variable,
        other => {
            unresolved.push(Unresolved {
                symbol: Some(id.clone()),
                reason: format!("unknown value kind `{other}`"),
            });
            Kind::Variable
        }
    };
    let mut s = base(&id, kind, &v.name, Some(pid), &v.doc, &v.deprecated);
    s.visibility = vis(&v.visibility);
    s.keep("kind", &v.kind);
    s.keep("visibility", &v.visibility);
    s.ty = Some(type_ref(cx, &v.ty));
    if !v.value.is_empty() {
        s.value = Some(v.value.clone());
    }
    out.push(s);
}
