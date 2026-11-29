//! Shared symbol helpers: member context, unions, visibility, labels, raw fields and docs.

use super::*;

#[derive(Clone, Copy)]
pub(super) enum MemberCx {
    Module,
    Class { enum_class: bool },
}
pub(super) fn flatten_union(e: &Value, out: &mut Vec<Value>) {
    if e.get("cls").and_then(Value::as_str) == Some("ExprBinOp")
        && e["operator"].as_str() == Some("|")
    {
        flatten_union(&e["left"], out);
        flatten_union(&e["right"], out);
    } else {
        out.push(e.clone());
    }
}
pub(super) fn has_dec(cx: &mut Ctx, decs: &[Value], name: &str) -> bool {
    decs.iter().any(|d| {
        let f = if d.get("cls").and_then(Value::as_str) == Some("ExprCall") {
            d["function"].clone()
        } else {
            d.clone()
        };
        last_seg(&cx.text(&f)) == name
    })
}
pub(super) fn vis(public: bool) -> Visibility {
    if public {
        Visibility::Public
    } else {
        Visibility::Private
    }
}
pub(super) fn labels(node: &Value) -> Vec<&str> {
    node.get("labels")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default()
}
pub(super) fn put_labels(s: &mut Symbol, node: &Value) {
    let l = labels(node);
    if !l.is_empty() {
        s.ext.insert("labels".into(), Value::from(l));
    }
}
/// Keep every raw griffe field of `node` (except the member tree, which becomes symbols) under
/// an `ext` key of the same name, so nothing in the input is lost. Existing keys win.
pub(super) fn stash(s: &mut Symbol, node: &Value) {
    if let Some(o) = node.as_object() {
        for (k, v) in o {
            if k != "members" {
                s.ext.entry(k.clone()).or_insert_with(|| v.clone());
            }
        }
    }
}
pub(super) fn docs_of(node: &Value) -> Option<String> {
    node.get("docstring")
        .and_then(|d| d.get("value"))
        .and_then(Value::as_str)
        .map(String::from)
}
pub(super) fn base_symbol(
    path: &str,
    kind: Kind,
    node: &Value,
    parent: &str,
    public: bool,
) -> Symbol {
    let name = last_seg(path);
    let mut s = Symbol::new(path, kind, name);
    s.parent = Some(parent.to_string());
    s.visibility = vis(public);
    s.internal = underscore_private(name);
    s.docs = docs_of(node);
    s
}
