//! The method and constructor members of a class-like declaration.

use super::callable::callable;
use super::ctx::Ctx;
use super::helpers::{Obj, b, objs, s};
use crate::model::*;
use serde_json::json;

/// Adds the methods of a class-like declaration. A method without a name is reported as unresolved.
pub(super) fn method_members(
    o: &Obj,
    owner: &str,
    ctx: &Ctx,
    out: &mut Vec<Symbol>,
    unresolved: &mut Vec<Unresolved>,
) {
    for m in objs(o, "methods") {
        let Some(n) = s(m, "name") else {
            unresolved.push(Unresolved {
                symbol: Some(owner.into()),
                reason: "method without name".into(),
            });
            continue;
        };
        out.push(callable(
            format!("{owner}.{n}"),
            Kind::Method,
            n,
            m,
            Some(owner),
            ctx,
            unresolved,
        ));
    }
}

/// Adds the constructors of a class-like declaration, with their kind, redirection and implicit
/// flag.
pub(super) fn constructor_members(
    o: &Obj,
    owner: &str,
    ctx: &Ctx,
    out: &mut Vec<Symbol>,
    unresolved: &mut Vec<Unresolved>,
) {
    for c in objs(o, "constructors") {
        let n = s(c, "name").unwrap_or("new");
        let mut sym = callable(
            format!("{owner}.{n}"),
            Kind::Constructor,
            n,
            c,
            Some(owner),
            ctx,
            unresolved,
        );
        let ck = s(c, "ctorKind").unwrap_or("generative");
        if ck == "factory" {
            sym.modifiers.push("factory".into());
        }
        sym.ext.insert("ctorKind".into(), json!(ck));
        if let Some(r) = s(c, "redirectsTo") {
            sym.ext.insert("redirectsTo".into(), json!(r));
        }
        if b(c, "default") {
            sym.ext.insert("implicit".into(), json!(true));
        }
        out.push(sym);
    }
}
