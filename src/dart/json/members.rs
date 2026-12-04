//! Reads the members of a class-like declaration: its fields, enum constants, accessors, methods
//! and constructors.

use super::accessors::{getter_members, setter_members};
use super::ctx::Ctx;
use super::fields::{enum_cases, field_members};
use super::helpers::{Obj, arr, objs, s};
use super::routines::{constructor_members, method_members};
use crate::model::*;
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// Appends the members of the declaration `owner`, whose dump object is `o`, to `out`. An accessor
/// that a declared field stands for is dropped, and listed under `dedupedMembers` of the owner.
pub(super) fn members(
    o: &Obj,
    owner: &str,
    is_enum: bool,
    ctx: &Ctx,
    out: &mut Vec<Symbol>,
    unresolved: &mut Vec<Unresolved>,
) {
    let fields = objs(o, "fields");
    let getters = objs(o, "getters");
    let setters = objs(o, "setters");
    let const_objs = enum_constant_objs(o);
    let constants: Vec<String> = const_objs
        .iter()
        .filter_map(|c| s(c, "name").map(String::from))
        .collect();
    let getter_names: BTreeSet<&str> = getters.iter().filter_map(|g| s(g, "name")).collect();
    let setter_names: BTreeSet<&str> = setters.iter().filter_map(|g| s(g, "name")).collect();
    let mut drop_accessor: BTreeSet<&str> = constants.iter().map(String::as_str).collect();
    let owner_idx = out.len().saturating_sub(1);
    let mut deduped: Vec<Value> = vec![];
    field_members(
        &fields,
        &constants,
        &getter_names,
        &setter_names,
        owner,
        ctx,
        out,
        &mut deduped,
        &mut drop_accessor,
    );
    if is_enum {
        enum_cases(&const_objs, &fields, owner, ctx, out);
    }
    getter_members(
        &getters,
        owner,
        ctx,
        out,
        unresolved,
        &mut deduped,
        &drop_accessor,
    );
    setter_members(
        &setters,
        owner,
        ctx,
        out,
        unresolved,
        &mut deduped,
        &drop_accessor,
    );
    method_members(o, owner, ctx, out, unresolved);
    constructor_members(o, owner, ctx, out, unresolved);
    if !deduped.is_empty() && owner_idx < out.len() && out[owner_idx].id == owner {
        out[owner_idx]
            .ext
            .insert("dedupedMembers".into(), Value::Array(deduped));
    }
}

/// The enum constants of `o`. An enum constant is a name in the analyzer JSON, or an object with
/// its docs in the HTML path.
fn enum_constant_objs(o: &Obj) -> Vec<Obj> {
    arr(o, "constants")
        .into_iter()
        .filter_map(|v| match v {
            Value::String(n) => {
                let mut m = Obj::new();
                m.insert("name".into(), json!(n));
                Some(m)
            }
            Value::Object(m) => Some(m.clone()),
            _ => None,
        })
        .collect()
}
