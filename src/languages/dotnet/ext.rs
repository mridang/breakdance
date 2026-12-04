//! The one place .NET writes `Symbol.ext`. Each typed fact is turned into its JSON value here, so
//! no other file builds JSON.

use crate::languages::dotnet::model::ParamExt;
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// One `ext` entry, or none when the fact does not hold for the symbol.
pub(crate) type Fact = Option<(&'static str, Value)>;

/// The entry `key` with `value` when `cond` holds.
pub(crate) fn when(cond: bool, key: &'static str, value: impl Into<Value>) -> Fact {
    cond.then(|| (key, value.into()))
}

/// The entry `key` with `value` when the value is present.
pub(crate) fn opt(key: &'static str, value: Option<impl Into<Value>>) -> Fact {
    value.map(|v| (key, v.into()))
}

/// The entry `key` with `value`, always present (a null value is still an entry).
pub(crate) fn always(key: &'static str, value: impl Into<Value>) -> Fact {
    Some((key, value.into()))
}

/// The `ext` map of the facts that hold. Where two facts share a key, the later one wins.
pub(crate) fn map(facts: impl IntoIterator<Item = Fact>) -> BTreeMap<String, Value> {
    facts
        .into_iter()
        .flatten()
        .map(|(key, value)| (key.to_string(), value))
        .collect()
}

/// The `ext` map with one more entry, which replaces any entry with the same key.
pub(crate) fn with(
    ext: BTreeMap<String, Value>,
    key: &str,
    value: impl Into<Value>,
) -> BTreeMap<String, Value> {
    ext.into_iter()
        .chain(std::iter::once((key.to_string(), value.into())))
        .collect()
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
