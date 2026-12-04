//! The one place the Go adapter writes a symbol's `ext` map. The map holds JSON values of the
//! shared model, so every value the adapter stores there is built in this file, and the converter
//! only composes the entries these functions return.

use super::model::{NamedSpec, SignatureSpec};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// The `ext` entries of one symbol, keyed by name.
pub(crate) type Ext = BTreeMap<String, Value>;

/// One entry under the key.
fn entry(key: &str, value: Value) -> (String, Value) {
    (key.to_string(), value)
}

/// The text under the key, kept only when the text is not empty.
pub(crate) fn kept(key: &str, value: &str) -> Ext {
    (!value.is_empty())
        .then(|| entry(key, json!(value)))
        .into_iter()
        .collect()
}

/// The text under the key, even when the text is empty.
pub(crate) fn text(key: &str, value: &str) -> Ext {
    [entry(key, json!(value))].into_iter().collect()
}

/// `true` under the key when the condition holds, and nothing otherwise.
pub(crate) fn flag_if(on: bool, key: &str) -> Ext {
    on.then(|| entry(key, json!(true))).into_iter().collect()
}

/// The entries of several maps in one map. Keys are distinct across the parts of one symbol.
pub(crate) fn merged(parts: impl IntoIterator<Item = Ext>) -> Ext {
    parts.into_iter().flatten().collect()
}

/// The entries a function signature adds: the variadic flag with its last parameter's type, and the
/// results when there are any.
pub(crate) fn signature(sig: &SignatureSpec) -> Ext {
    let variadic_type = sig
        .variadic
        .then(|| sig.params.last())
        .flatten()
        .map(|last| entry("variadicParamType", json!(last.ty)));
    let results = (!sig.results.is_empty()).then(|| {
        entry(
            "results",
            Value::Array(sig.results.iter().map(result).collect()),
        )
    });
    flag_if(sig.variadic, "variadic")
        .into_iter()
        .chain(variadic_type)
        .chain(results)
        .collect()
}

/// One result as JSON: its type, and its name when it has one.
fn result(r: &NamedSpec) -> Value {
    if r.name.is_empty() {
        json!({"type": r.ty})
    } else {
        json!({"name": r.name, "type": r.ty})
    }
}
