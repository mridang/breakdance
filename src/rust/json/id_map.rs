//! Rustdoc JSON conversion of id_map, tagged, st, item_kind and others.

use crate::model::{Supertype, Unresolved};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};


pub(crate) fn id_map(v: Option<&Value>) -> Option<BTreeMap<u64, &Value>> {
    let m = v?.as_object()?;
    let mut out = BTreeMap::new();
    for (k, v) in m {
        out.insert(k.parse::<u64>().ok()?, v);
    }
    Some(out)
}

/// A single-key tagged enum `{ "tag": payload }`.
pub(crate) fn tagged(v: &Value) -> Option<(&str, &Value)> {
    let m = v.as_object()?;
    if m.len() == 1 {
        m.iter().next().map(|(k, v)| (k.as_str(), v))
    } else {
        None
    }
}

pub(crate) fn st(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}

pub(crate) fn item_kind(item: &Value) -> (&str, &Value) {
    tagged(&item["inner"]).unwrap_or(("unknown", &Value::Null))
}

pub(crate) fn is_public(item: &Value) -> bool {
    item["visibility"].as_str() == Some("public")
}

pub(crate) fn ns_of_kind(kind: &str) -> char {
    match kind {
        "function" | "constant" | "static" | "assoc_const" => 'v',
        "macro" | "proc_macro" | "proc_attribute" | "proc_derive" => 'm',
        _ => 't',
    }
}

pub(crate) struct Entry {
    pub(crate) name: String,
    pub(crate) target: Option<u64>,
    pub(crate) ns: char,
}

pub(crate) struct Ctx<'a> {
    pub(crate) index: BTreeMap<u64, &'a Value>,
    pub(crate) paths: BTreeMap<u64, &'a Value>,
    pub(crate) crates: BTreeMap<u64, String>,
    pub(crate) crate_name: String,
    /// item id -> public path -> id of the module the path goes through.
    pub(crate) reach: BTreeMap<u64, BTreeMap<String, u64>>,
    pub(crate) canon: BTreeMap<u64, String>,
    /// Non-public item id -> the module it is defined in (see `add_unreached`).
    pub(crate) private_parent: BTreeMap<u64, u64>,
    /// (path, container module, target id, name) of re-exported foreign items.
    pub(crate) ext_reexports: Vec<(String, u64, u64)>,
    /// Ids of index items whose raw JSON was stored on a symbol (`ext["rustdoc_item"]`).
    pub(crate) emitted: RefCell<BTreeSet<u64>>,
    pub(crate) unresolved: RefCell<Vec<Unresolved>>,
}

#[derive(Default)]
pub(crate) struct Acc {
    pub(crate) supertypes: Vec<Supertype>,
    pub(crate) impls: Vec<Value>,
}
