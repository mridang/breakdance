//! Accessors for TypeDoc JSON nodes: string, number, flag, list and literal reads.

use super::*;

pub(crate) fn st<'a>(v: &'a Value, k: &str) -> Option<&'a str> {
    v.get(k).and_then(Value::as_str)
}

pub(crate) fn kind_of(v: &Value) -> u64 {
    v.get("kind").and_then(Value::as_u64).unwrap_or(0)
}

pub(crate) fn id_of(v: &Value) -> Option<i64> {
    v.get("id").and_then(Value::as_i64)
}

pub(crate) fn flag(v: &Value, k: &str) -> bool {
    v.get("flags")
        .and_then(|f| f.get(k))
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

pub(crate) fn list<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    v.get(k)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

pub(crate) fn name_of(v: &Value) -> &str {
    st(v, "name").unwrap_or("")
}

pub(crate) fn lit(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => serde_json::to_string(s).unwrap_or_default(),
        Some(Value::Null) | None => "null".into(),
        Some(Value::Object(o)) => {
            let neg = o.get("negative").and_then(Value::as_bool).unwrap_or(false);
            let n = o.get("value").and_then(Value::as_str).unwrap_or("0");
            format!("{}{n}n", if neg { "-" } else { "" })
        }
        Some(other) => other.to_string(),
    }
}
