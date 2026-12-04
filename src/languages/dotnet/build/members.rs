//! Builds the symbols of the members of one type, and the numbering of enum cases.

use super::facts::TypeFacts;
use crate::languages::dotnet::ctx::ctx::Ctx;
use crate::languages::dotnet::ext;
use crate::languages::dotnet::member::naming::member_name;
use crate::languages::dotnet::raw::node::Node;
use crate::languages::dotnet::symbol::generics::number_enum_cases;
use crate::languages::dotnet::symbol::members::{MemberSite, member_symbol};
use crate::model::*;

/// Builds the member symbols of a type, skipping compiler-generated and template members.
pub(crate) fn type_members(
    t: &Node,
    ctx: &Ctx<'_>,
    facts: &TypeFacts<'_>,
    unresolved: &mut Vec<Unresolved>,
) -> Vec<Symbol> {
    let sealed_or_static =
        facts.mods.iter().any(|m| m == "sealed" || m == "static") || facts.kind == Kind::Struct;
    let mut members = vec![];
    for m in &t.children {
        let name = member_name(&m.uid, &t.uid);
        if name.contains('<') || name.contains('$') || name == ".cctor" {
            continue;
        }
        if let Some(sym) = member_symbol(
            ctx,
            MemberSite {
                owner: t,
                scope: &facts.scope,
                context: facts.context,
                type_vis: facts.tvis,
                sealed_or_static,
                type_kind: facts.kind,
            },
            m,
            unresolved,
        ) {
            members.push(sym);
        }
    }
    if facts.kind == Kind::Enum {
        if t.values_unrendered {
            for m in members.iter_mut().filter(|m| m.kind == Kind::EnumCase) {
                ext::set(&mut m.ext, "value_unrendered", true);
            }
        } else {
            number_enum_cases(&mut members);
        }
    }
    members
}
