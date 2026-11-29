//! Small helpers over the Griffe JSON: type parameters, names, kinds and member maps.

use super::*;

pub(super) fn tparam_names(node: &Value) -> Vec<String> {
    node.get("type_parameters")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|p| p.get("name").and_then(Value::as_str).map(String::from))
                .collect()
        })
        .unwrap_or_default()
}
/// Name of the callee in `TypeVar("T")` or `typing.TypeVar("T")`.
pub(super) fn callee_name(call: &Value) -> Option<&str> {
    let f = call.get("function")?;
    match f.get("cls").and_then(Value::as_str) {
        Some("ExprName") => f.get("name").and_then(Value::as_str),
        Some("ExprAttribute") => f
            .get("values")?
            .as_array()?
            .last()?
            .get("name")
            .and_then(Value::as_str),
        _ => None,
    }
}
pub(super) fn is_typevar_decl(node: &Value) -> bool {
    kind_of(node) == "attribute"
        && node.get("value").is_some_and(|v| {
            v.get("cls").and_then(Value::as_str) == Some("ExprCall")
                && matches!(
                    callee_name(v),
                    Some("TypeVar" | "ParamSpec" | "TypeVarTuple")
                )
        })
}
pub(super) fn kind_of(v: &Value) -> &str {
    v.get("kind").and_then(Value::as_str).unwrap_or("")
}
pub(super) fn members(v: &Value) -> Option<&serde_json::Map<String, Value>> {
    v.get("members").and_then(Value::as_object)
}
pub(super) fn is_dunder(name: &str) -> bool {
    name.len() > 4 && name.starts_with("__") && name.ends_with("__")
}
pub(super) fn underscore_private(name: &str) -> bool {
    name.starts_with('_') && !is_dunder(name)
}
pub(super) fn last_seg(s: &str) -> &str {
    s.rsplit('.').next().unwrap_or(s)
}
pub(super) fn unquote(s: &str) -> String {
    let t = s
        .trim()
        .trim_start_matches(['r', 'b', 'f', 'R', 'B', 'F', 'u', 'U']);
    for q in ["\"\"\"", "'''", "\"", "'"] {
        if t.len() >= 2 * q.len() && t.starts_with(q) && t.ends_with(q) {
            return t[q.len()..t.len() - q.len()]
                .replace("\\n", "\n")
                .replace("\\'", "'")
                .replace("\\\"", "\"");
        }
    }
    s.trim().to_string()
}
pub(super) fn is_quoted(s: &str) -> bool {
    let t = s.trim();
    t.len() >= 2
        && (t.starts_with('\'') || t.starts_with('"'))
        && t.ends_with(t.chars().next().unwrap())
}
