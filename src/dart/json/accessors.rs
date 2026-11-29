//! The getter and setter members of a class-like declaration.

use super::callable::callable;
use super::ctx::Ctx;
use super::helpers::{Obj, s};
use crate::model::*;
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// Adds the getters of a class-like declaration. A getter whose name a declared field stands for is
/// kept aside under `deduped`.
pub(super) fn getter_members(
    getters: &[&Obj],
    owner: &str,
    ctx: &Ctx,
    out: &mut Vec<Symbol>,
    unresolved: &mut Vec<Unresolved>,
    deduped: &mut Vec<Value>,
    drop_accessor: &BTreeSet<&str>,
) {
    for &g in getters {
        let Some(n) = s(g, "name") else { continue };
        if drop_accessor.contains(n) {
            deduped.push(json!({"section": "getters", "member": g}));
            continue;
        }
        let mut sym = callable(
            format!("{owner}.{n}"),
            Kind::Property,
            n,
            g,
            Some(owner),
            ctx,
            unresolved,
        );
        sym.modifiers.push("get".into());
        sym.ty = sym.signature.as_ref().and_then(|x| x.returns.clone());
        out.push(sym);
    }
}

/// Adds the setters of a class-like declaration. A setter whose name a declared field stands for is
/// kept aside under `deduped`.
pub(super) fn setter_members(
    setters: &[&Obj],
    owner: &str,
    ctx: &Ctx,
    out: &mut Vec<Symbol>,
    unresolved: &mut Vec<Unresolved>,
    deduped: &mut Vec<Value>,
    drop_accessor: &BTreeSet<&str>,
) {
    for &g in setters {
        let Some(n) = s(g, "name") else { continue };
        if drop_accessor.contains(n) {
            deduped.push(json!({"section": "setters", "member": g}));
            continue;
        }
        let mut sym = callable(
            format!("{owner}.{n}="),
            Kind::Property,
            n,
            g,
            Some(owner),
            ctx,
            unresolved,
        );
        sym.modifiers.push("set".into());
        sym.ty = sym
            .signature
            .as_ref()
            .and_then(|x| x.params.first())
            .and_then(|p| p.ty.clone());
        out.push(sym);
    }
}
