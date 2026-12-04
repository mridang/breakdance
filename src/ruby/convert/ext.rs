//! Stores the raw YARD and RBS fields that have no model slot in a symbol's extension map.

use crate::base::html::Entry;
use crate::ruby::dump::{RMember, RbSig};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// Adds `val` under `key`; a second distinct value turns the entry into a list.
pub(crate) fn put(ext: &mut BTreeMap<String, Value>, key: &str, val: Value) {
    match ext.get_mut(key) {
        None => {
            ext.insert(key.into(), val);
        }
        Some(Value::Array(a)) if a.first().is_some_and(|f| f.is_array()) || !val.is_array() => {
            if !a.contains(&val) {
                a.push(val);
            }
        }
        Some(cur) => {
            if *cur != val {
                let old = cur.take();
                *cur = json!([old, val]);
            }
        }
    }
}

/// Stores the raw YARD method fields that have no model slot.
pub(crate) fn yard_method_ext(ext: &mut BTreeMap<String, Value>, m: &Entry<RbSig>) {
    let s = &m.sig;
    put(ext, "scope", json!(s.scope.word()));
    if let Some(v) = s.visibility {
        put(ext, "visibility", json!(v.word()));
    }
    put(ext, "path", json!(m.path));
    if let Some(v) = &s.file {
        put(ext, "file", json!(v));
    }
    if let Some(v) = s.line {
        put(ext, "line", json!(v));
    }
    if s.explicit {
        put(ext, "explicit", json!(true));
    }
    if s.accessor {
        put(ext, "attr", json!(true));
    }
    if !s.params.is_empty() {
        let raw: Vec<Value> = s
            .params
            .iter()
            .map(|p| json!({"name": p.name, "default": p.default}))
            .collect();
        put(ext, "params", json!(raw));
    }
    if !s.tags.is_empty() {
        put(ext, "tags", json!(s.tags));
    }
}

/// Stores the raw RBS member fields that have no model slot.
pub(crate) fn rbs_member_ext(ext: &mut BTreeMap<String, Value>, m: &RMember) {
    put(ext, "member", json!(m.member));
    if let Some(v) = &m.kind {
        put(ext, "kind", json!(v));
    }
    if let Some(v) = &m.visibility {
        put(ext, "rbs_visibility", json!(v));
    }
    if let Some(v) = &m.ty {
        put(ext, "rbs_type", json!(v));
    }
    for o in &m.overloads {
        put(ext, "overloads", json!(o));
    }
}
