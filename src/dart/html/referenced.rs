//! The libraries each type name the pages reference is declared in.

use super::super::json::Obj;
use super::context::Cx;
use serde_json::{Value, json};

/// The libraries each referenced type name is declared in: the links the pages make, and the
/// classes and stubs the dump declares, which belong to this package's entry library.
pub(super) fn referenced_types(root: &Obj, cx: &Cx, prefix: &str) -> Obj {
    let mut referenced = Obj::new();
    for (n, libs) in &cx.refs {
        referenced.insert(n.clone(), json!(libs));
    }
    for n in ["classes", "hidden"] {
        for d in root.get(n).and_then(Value::as_array).into_iter().flatten() {
            if let Some(name) = d.get("name").and_then(Value::as_str) {
                referenced
                    .entry(name.to_string())
                    .or_insert(json!([prefix]));
            }
        }
    }
    referenced
}
