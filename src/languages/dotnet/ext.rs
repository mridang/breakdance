//! The one place .NET writes `Symbol.ext`. Each typed fact is set here as its JSON value, so no
//! other file builds JSON.

use crate::languages::dotnet::member::callable::ParamExt;
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// Sets one `ext` entry from a typed value.
pub(crate) fn set(ext: &mut BTreeMap<String, Value>, key: &str, value: impl Into<Value>) {
    ext.insert(key.into(), value.into());
}

/// The `parameters` extension of a callable: one object per parameter, in declaration order.
pub(crate) fn parameters(params: &[ParamExt]) -> Value {
    Value::Array(
        params
            .iter()
            .map(|p| {
                json!({
                    "name": p.name,
                    "modifier": p.modifier,
                    "this": p.this,
                    "nullable": p.nullable,
                })
            })
            .collect(),
    )
}
