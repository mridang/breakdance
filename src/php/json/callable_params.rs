//! The parameters of one callable as the model holds them, and the raw input of each parameter.

use super::callables::*;
use super::ctx::*;
use super::ext::*;
use super::literal::*;
use crate::model::*;
use serde_json::{Value, json};

/// The native parameters of a callable, and the raw input object of each one (kept in `ext`).
pub(crate) fn native_params(ctx: &Ctx, m: &Method, ns: &str) -> (Vec<Param>, Vec<Value>) {
    let mut params = vec![];
    let mut raw_params = vec![];
    for p in &m.parameters {
        let mut o = serde_json::Map::new();
        o.insert("name".into(), json!(p.name));
        if let Some(n) = p.position {
            o.insert("position".into(), json!(n));
        }
        if let Some(k) = p.ty.as_ref().and_then(|t| t.kind.as_ref()) {
            o.insert("type_kind".into(), json!(k));
        }
        for (key, v) in [
            ("type_nullable", p.ty.as_ref().is_some_and(|t| t.nullable)),
            ("optional", p.optional),
            ("variadic", p.variadic),
            ("byRef", p.by_ref),
            ("promoted", p.promoted),
        ] {
            if v {
                o.insert(key.into(), json!(true));
            }
        }
        raw_params.push(Value::Object(o));
        let pk = if p.variadic {
            ParamKind::Variadic
        } else if p.by_ref {
            ParamKind::ByRef
        } else {
            ParamKind::Positional
        };
        let default = p.default.as_ref().map(|d| {
            if let Some(c) = d.get("const").and_then(|c| c.as_str()) {
                c.to_string()
            } else {
                php_literal(d.get("value").unwrap_or(&Value::Null))
            }
        });
        let _ = (&p.attributes, p.promoted);
        params.push(Param {
            name: p.name.clone(),
            kind: pk,
            ty: p.ty.as_ref().map(|t| native_ty(ctx, t, ns)),
            optional: p.optional || p.variadic,
            default,
        });
    }
    (params, raw_params)
}
