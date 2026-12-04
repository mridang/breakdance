//! The parameters of one callable as the model holds them, and the input object of each parameter.

use crate::model::*;
use crate::php::convert::ctx::*;
use crate::php::convert::ext::*;
use crate::php::input::Method;
use serde_json::{Map, Value};

/// The native parameters of a callable, and the input object of each one (kept in `ext`).
pub(crate) fn native_params(ctx: &Ctx, m: &Method, ns: &str) -> (Vec<Param>, Vec<Value>) {
    let mut params = vec![];
    let mut raw_params = vec![];
    for p in &m.parameters {
        let mut o = Map::new();
        o.insert("name".into(), Value::String(p.name.clone()));
        if let Some(n) = p.position {
            o.insert("position".into(), Value::from(n));
        }
        for (key, v) in [
            ("type_nullable", p.ty.as_ref().is_some_and(|t| t.nullable)),
            ("optional", p.optional),
            ("variadic", p.variadic),
            ("byRef", p.by_ref),
        ] {
            if v {
                o.insert(key.into(), Value::Bool(true));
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
        params.push(Param {
            name: p.name.clone(),
            kind: pk,
            ty: p.ty.as_ref().map(|t| native_ty(ctx, t, ns)),
            optional: p.optional || p.variadic,
            default: p.default.clone(),
        });
    }
    (params, raw_params)
}
