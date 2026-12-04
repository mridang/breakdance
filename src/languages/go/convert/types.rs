//! Converts a named type from a dump into a type symbol, with its supertypes and members.

use super::context::{ConvertContext, tparam_names};
use super::ext::Facts;
use super::members::{adapt_fields, adapt_methods};
use super::symbol::{base, type_params, vis};
use super::type_ref::type_ref;
use crate::languages::go::dump::TypeSpec;
use crate::model::*;

/// Adds the type symbol and then its fields and methods to the output, reporting unknown kinds.
pub fn adapt_type(
    cx: &ConvertContext<'_>,
    pid: &str,
    t: &TypeSpec,
    out: &mut Vec<Symbol>,
    unresolved: &mut Vec<Unresolved>,
) {
    let tid = format!("{pid}.{}", t.name);
    let kind = match t.kind.as_str() {
        "struct" => Kind::Struct,
        "interface" => Kind::Interface,
        "alias" | "defined" => Kind::TypeAlias,
        other => {
            unresolved.push(Unresolved {
                symbol: Some(tid.clone()),
                reason: format!("unknown type kind `{other}`"),
            });
            Kind::Other
        }
    };
    let mut s = base(&tid, kind, &t.name, Some(pid), &t.doc, &t.deprecated);
    s.visibility = vis(&t.visibility);
    s.keep("kind", &t.kind);
    s.keep("visibility", &t.visibility);
    let tcx = cx.with_tparams(tparam_names(&t.type_params));
    s.type_params = type_params(&tcx, &t.type_params);
    match t.kind.as_str() {
        "alias" => {
            s.modifiers.push("alias".into());
            s.ty = Some(type_ref(&tcx, &t.alias_of));
        }
        "defined" => {
            s.modifiers.push("defined".into());
            s.ty = Some(type_ref(&tcx, &t.underlying));
        }
        _ => {}
    }
    for e in &t.embeds {
        s.supertypes.push(Supertype {
            relation: "embeds".into(),
            ty: type_ref(&tcx, e),
        });
    }
    for f in &t.fields {
        if f.embedded {
            s.supertypes.push(Supertype {
                relation: "embeds".into(),
                ty: type_ref(&tcx, &f.ty),
            });
        }
    }
    out.push(s);
    adapt_fields(&tcx, &tid, t, out);
    adapt_methods(cx, &tid, t, out);
}
