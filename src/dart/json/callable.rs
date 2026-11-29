//! Builds the symbols of callables (functions, methods, accessors and constructors) and of fields.

use super::ctx::Ctx;
use super::helpers::{Obj, b, objs, s};
use super::signature::signature;
use super::symbol::{base, type_params};
use super::type_ref::type_ref;
use crate::model::*;
use serde_json::{Map, Value};

/// Builds the symbol of a callable: its signature, parameters, return type and modifiers.
pub(super) fn callable(
    id: String,
    kind: Kind,
    name: &str,
    o: &Obj,
    parent: Option<&str>,
    ctx: &Ctx,
    unresolved: &mut Vec<Unresolved>,
) -> Symbol {
    let mut sym = base(id.clone(), kind, name, o, parent, ctx);
    sym.type_params = type_params(o, ctx);
    let (sig, flags) = signature(o, ctx, unresolved, &id);
    sym.signature = Some(sig);
    let raw_params: Vec<Value> = objs(o, "parameters")
        .into_iter()
        .map(|p| {
            let mut m = Map::new();
            for key in ["name", "kind", "nullable"] {
                if let Some(v) = p.get(key) {
                    m.insert(key.to_string(), v.clone());
                }
            }
            Value::Object(m)
        })
        .collect();
    if !raw_params.is_empty() {
        sym.ext
            .insert("parameters".into(), Value::Array(raw_params));
    }
    if flags.as_object().is_some_and(|m| !m.is_empty()) {
        sym.ext.insert("paramFlags".into(), flags);
    }
    for (key, m) in [
        ("static", "static"),
        ("abstract", "abstract"),
        ("external", "external"),
        ("async", "async"),
        ("generator", "generator"),
        ("const", "const"),
    ] {
        if b(o, key) {
            sym.modifiers.push(m.to_string());
        }
    }
    sym
}

pub(super) fn field_sym(
    id: String,
    name: &str,
    o: &Obj,
    parent: Option<&str>,
    ctx: &Ctx,
    top: bool,
) -> Symbol {
    let konst = b(o, "const");
    let kind = match (top, konst) {
        (true, true) => Kind::Constant,
        (true, false) => Kind::Variable,
        (false, true) if b(o, "static") => Kind::Constant,
        _ => Kind::Field,
    };
    let mut sym = base(id, kind, name, o, parent, ctx);
    for (key, m) in [
        ("static", "static"),
        ("final", "final"),
        ("const", "const"),
        ("late", "late"),
    ] {
        if b(o, key) {
            sym.modifiers.push(m.to_string());
        }
    }
    sym.ty = s(o, "type").map(|t| type_ref(t, o.get("nullable").and_then(Value::as_bool), ctx));
    sym.value = s(o, "initializer").map(String::from);
    sym
}
