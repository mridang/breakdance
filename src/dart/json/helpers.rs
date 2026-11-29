//! Typed reads of the JSON objects in the dump, and whitespace normalization.

use serde_json::{Map, Value};

/// A JSON object of the dump.
pub(crate) type Obj = Map<String, Value>;

/// The string under `k` in `o`, if it is one.
pub(super) fn s<'a>(o: &'a Obj, k: &str) -> Option<&'a str> {
    o.get(k).and_then(Value::as_str)
}

/// Whether `k` is a boolean true in `o`.
pub(super) fn b(o: &Obj, k: &str) -> bool {
    o.get(k).and_then(Value::as_bool).unwrap_or(false)
}

/// The values of the array under `k`, empty when it is absent.
pub(super) fn arr<'a>(o: &'a Obj, k: &str) -> Vec<&'a Value> {
    o.get(k)
        .and_then(Value::as_array)
        .map(|a| a.iter().collect())
        .unwrap_or_default()
}

/// The objects of the array under `k`.
pub(super) fn objs<'a>(o: &'a Obj, k: &str) -> Vec<&'a Obj> {
    arr(o, k).into_iter().filter_map(Value::as_object).collect()
}

/// The strings of the array under `k`.
pub(super) fn strs(o: &Obj, k: &str) -> Vec<String> {
    arr(o, k)
        .into_iter()
        .filter_map(|v| v.as_str().map(String::from))
        .collect()
}

/// Collapses runs of whitespace to single spaces.
pub(crate) fn norm(t: &str) -> String {
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}
