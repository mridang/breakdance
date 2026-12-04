//! Converts one class record of the dump into a type symbol, then its members.

use super::context::Ctx;
use super::member::adapt_member;
use super::modifiers::split_vis;
use super::type_heritage::{supertypes, type_metadata};
use super::type_params::{scope_vars, type_params};
use crate::languages::java::dump::{JType, MemberKind, Nesting, TypeKind};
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
    let kind = match t.kind {
        TypeKind::Enum => Kind::Enum,
        TypeKind::Interface => Kind::Interface,
        TypeKind::AnnotationType => Kind::Annotation,
        TypeKind::Class | TypeKind::Record => Kind::Class,
    };
    let mut cx = Ctx {
        vars: scope_vars(&id, &root.decl),
        ..root.clone()
    };
    let mut s = Symbol::new(id.clone(), kind, name);
    if t.nesting == Nesting::Member {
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
        let ord = if m.kind == MemberKind::EnumConstant {
            ordinal += 1;
            Some(ordinal - 1)
        } else {
            None
        };
        out.push(adapt_member(m, &id, &mut cx, ord));
    }
}
