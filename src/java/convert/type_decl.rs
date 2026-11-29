//! Converts one class record of the dump into a type symbol, then its members.

use super::context::Ctx;
use super::member::adapt_member;
use super::modifiers::split_vis;
use super::type_heritage::{supertypes, type_metadata};
use super::type_params::{scope_vars, type_params};
use crate::java::dump::JType;
use crate::model::{Kind, Symbol, Unresolved};

/// Adds the type symbol and the symbols of its members, in declaration order.
pub(crate) fn adapt_type(
    t: &JType,
    root: &Ctx,
    out: &mut Vec<Symbol>,
    unresolved: &mut Vec<Unresolved>,
) {
    let id = t.qualified_name.clone();
    let name = id.rsplit('.').next().unwrap_or(&id).to_string();
    let kind = match t.kind.as_str() {
        "ENUM" => Kind::Enum,
        "INTERFACE" => Kind::Interface,
        "ANNOTATION_TYPE" => Kind::Annotation,
        "CLASS" | "RECORD" => Kind::Class,
        _ => {
            unresolved.push(Unresolved {
                symbol: Some(id.clone()),
                reason: format!("unknown type kind {}", t.kind),
            });
            Kind::Other
        }
    };
    let mut cx = Ctx {
        vars: scope_vars(&id, &root.decl),
        ..root.clone()
    };
    let mut s = Symbol::new(id.clone(), kind, name);
    if t.nesting == "MEMBER" {
        s.parent = id
            .rsplit_once('.')
            .map(|(p, _)| p.to_string())
            .filter(|p| cx.types.contains(p));
    }
    let (vis, mods) = split_vis(&t.modifiers);
    s.visibility = vis;
    s.modifiers = mods;
    s.type_params = type_params(&t.type_parameters, &cx);
    supertypes(t, kind, &cx, &mut s, unresolved);
    type_metadata(t, &mut s);
    out.push(s);

    let mut ordinal = 0;
    for m in &t.members {
        let ord = if m.kind == "ENUM_CONSTANT" {
            ordinal += 1;
            Some(ordinal - 1)
        } else {
            None
        };
        if let Some(sym) = adapt_member(m, &id, &mut cx, ord, unresolved) {
            out.push(sym);
        }
    }
}
