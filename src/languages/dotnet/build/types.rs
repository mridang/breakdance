//! Builds the symbols of one type declaration: the type itself, its members and its delegate
//! signature.

use super::annotate::annotate_type;
use super::delegate::attach_invoke;
use super::facts::{TypeFacts, type_facts};
use super::members::type_members;
use crate::languages::dotnet::clr::generics::type_variance;
use crate::languages::dotnet::clr::names::clr_text;
use crate::languages::dotnet::ctx::ctx::Ctx;
use crate::languages::dotnet::ext;
use crate::languages::dotnet::raw::node::Node;
use crate::languages::dotnet::symbol::generics::type_params;
use crate::languages::dotnet::symbol::names::strip_arity;
use crate::model::*;
use std::collections::BTreeMap;

/// Returns the symbols of one type declaration: the type first, then its members.
pub(crate) fn type_entries(
    t: &Node,
    ctx: &Ctx<'_>,
    by_uid: &BTreeMap<&str, &Node>,
    unresolved: &mut Vec<Unresolved>,
) -> Vec<Symbol> {
    let facts = type_facts(t, by_uid);
    let mut s = type_symbol(t, ctx, &facts);
    annotate_type(&mut s, t, &facts);
    if t.kind == "delegate" {
        attach_invoke(&mut s, t, ctx, &facts);
        return vec![s];
    }
    let mut out = vec![s];
    out.extend(type_members(t, ctx, &facts, unresolved));
    out
}

/// Builds the core symbol of a type: its id, kind, visibility, type parameters and supertypes.
fn type_symbol(t: &Node, ctx: &Ctx<'_>, facts: &TypeFacts<'_>) -> Symbol {
    let kind = facts.kind;
    let mut s = Symbol::new(t.uid.clone(), kind, strip_arity(&t.uid, facts.parent_type));
    s.parent = facts.parent_type.map(|p| p.to_string());
    s.visibility = facts.tvis;
    s.modifiers = facts.mods.clone();
    s.type_params = type_params(
        ctx,
        t.syntax.as_ref(),
        facts.rest,
        &facts.scope,
        &type_variance(facts.rest),
    );
    if let Some(base) = t
        .inheritance
        .iter()
        .map(String::as_str)
        .rfind(|b| !matches!(*b, "System.Object" | "System.ValueType" | "System.Enum"))
    {
        let clr = clr_text(base, &facts.scope.tps, &facts.scope.mps);
        s.supertypes.push(Supertype {
            relation: "extends".into(),
            ty: ctx.parse(&clr, &facts.scope.names()),
        });
    }
    if kind != Kind::Enum {
        let rel = if kind == Kind::Interface {
            "extends"
        } else {
            "implements"
        };
        for i in t.implements.iter().map(String::as_str) {
            s.supertypes.push(Supertype {
                relation: rel.into(),
                ty: ctx.parse(
                    &clr_text(i, &facts.scope.tps, &facts.scope.mps),
                    &facts.scope.names(),
                ),
            });
        }
        if !t.implements.is_empty() {
            ext::set(&mut s.ext, "interfaces_flattened", true);
        }
    }
    s
}
