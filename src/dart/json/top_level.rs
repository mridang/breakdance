//! The top-level functions, getters and setters, and variables of the entry library.

use super::callable::{callable, field_sym};
use super::ctx::Ctx;
use super::helpers::{Obj, objs, s};
use crate::model::*;
use serde_json::json;

/// Adds the top-level functions, each under its exported name.
pub(super) fn top_level_functions(
    root: &Obj,
    ctx: &Ctx,
    out: &mut Vec<Symbol>,
    unresolved: &mut Vec<Unresolved>,
) {
    for f in objs(root, "functions") {
        let Some(name) = s(f, "exportedAs").or(s(f, "name")) else {
            continue;
        };
        let mut sym = callable(
            ctx.top_id(name),
            Kind::Function,
            name,
            f,
            None,
            ctx,
            unresolved,
        );
        sym.modifiers.retain(|m| m != "static");
        if let Some(dl) = s(f, "declaredIn") {
            sym.ext.insert("declaredIn".into(), json!(dl));
        }
        out.push(sym);
    }
}

/// Adds the top-level getters and setters. A setter is keyed with a trailing `=`.
pub(super) fn top_level_accessors(
    root: &Obj,
    ctx: &Ctx,
    out: &mut Vec<Symbol>,
    unresolved: &mut Vec<Unresolved>,
) {
    for (key, set) in [("getters", false), ("setters", true)] {
        for g in objs(root, key) {
            let Some(name) = s(g, "exportedAs").or(s(g, "name")) else {
                continue;
            };
            let id = if set {
                format!("{}=", ctx.top_id(name))
            } else {
                ctx.top_id(name)
            };
            let mut sym = callable(id, Kind::Property, name, g, None, ctx, unresolved);
            sym.modifiers.retain(|m| m != "static");
            sym.modifiers.push(if set { "set" } else { "get" }.into());
            sym.ty = if set {
                sym.signature
                    .as_ref()
                    .and_then(|x| x.params.first())
                    .and_then(|p| p.ty.clone())
            } else {
                sym.signature.as_ref().and_then(|x| x.returns.clone())
            };
            sym.ext.insert("topLevelVariable".into(), json!(true));
            if let Some(dl) = s(g, "declaredIn") {
                sym.ext.insert("declaredIn".into(), json!(dl));
            }
            out.push(sym);
        }
    }
}

/// Adds the top-level variables of the library, as fields of the library.
pub(super) fn top_level_variables(root: &Obj, ctx: &Ctx, out: &mut Vec<Symbol>) {
    for f in objs(root, "variables") {
        let Some(name) = s(f, "exportedAs").or(s(f, "name")) else {
            continue;
        };
        let mut sym = field_sym(ctx.top_id(name), name, f, None, ctx, true);
        if let Some(dl) = s(f, "declaredIn") {
            sym.ext.insert("declaredIn".into(), json!(dl));
        }
        out.push(sym);
    }
}
