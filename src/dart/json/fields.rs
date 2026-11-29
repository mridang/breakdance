//! The field members of a class-like declaration and the enum cases of an enum.

use super::callable::field_sym;
use super::ctx::Ctx;
use super::helpers::{Obj, b, s};
use super::symbol::base;
use super::type_ref::type_ref;
use crate::model::*;
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// Adds the declared fields of a class-like declaration. A synthetic field backed by an accessor is
/// kept aside under `deduped`; any other field drops the accessors of its name.
pub(super) fn field_members<'a>(
    fields: &[&'a Obj],
    constants: &[String],
    getter_names: &BTreeSet<&str>,
    setter_names: &BTreeSet<&str>,
    owner: &str,
    ctx: &Ctx,
    out: &mut Vec<Symbol>,
    deduped: &mut Vec<Value>,
    drop_accessor: &mut BTreeSet<&'a str>,
) {
    for &f in fields {
        let Some(n) = s(f, "name") else { continue };
        let synthetic = b(f, "synthetic");
        let has_acc = getter_names.contains(n) || setter_names.contains(n);
        if constants.iter().any(|c| c == n) {
            continue;
        }
        if synthetic && has_acc {
            deduped.push(json!({"section": "fields", "member": f}));
            continue;
        }
        drop_accessor.insert(n);
        out.push(field_sym(
            format!("{owner}.{n}"),
            n,
            f,
            Some(owner),
            ctx,
            false,
        ));
    }
}

/// Adds the enum cases of an enum: each constant is typed by the enum and takes the initializer of
/// its field, when the enum declares one.
pub(super) fn enum_cases(
    const_objs: &[Obj],
    fields: &[&Obj],
    owner: &str,
    ctx: &Ctx,
    out: &mut Vec<Symbol>,
) {
    for co in const_objs {
        let Some(c) = s(co, "name") else { continue };
        let init = fields.iter().find(|f| s(f, "name") == Some(c));
        let mut sym = base(
            format!("{owner}.{c}"),
            Kind::EnumCase,
            c,
            init.copied().unwrap_or(co),
            Some(owner),
            ctx,
        );
        sym.ty = Some(type_ref(
            owner.rsplit('#').next().unwrap_or(owner),
            Some(false),
            ctx,
        ));
        sym.value = init.and_then(|f| s(f, "initializer")).map(String::from);
        out.push(sym);
    }
}
