//! The state of one `dart doc` conversion, shared by the pages it reads.

use super::super::json::Obj;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// The state of one conversion: the libraries, the type links found and the names left unlinked.
pub(super) struct Cx {
    /// The package the pages document.
    pub(super) package: String,
    /// Library directory (`demo_lib`) to the id prefix of its entry file.
    pub(super) libs: BTreeMap<String, String>,
    /// Type name to the libraries its links point to.
    pub(super) refs: BTreeMap<String, BTreeSet<String>>,
    /// Identifiers that appear in types without a link.
    pub(super) unlinked: BTreeSet<String>,
    /// Type parameter names on the page being read.
    pub(super) tparams: BTreeSet<String>,
    /// The `Implementation` source of each member page, by (owner, name).
    pub(super) member_decl: BTreeMap<(String, String), String>,
    /// The entry library's name: the owner of its top-level members.
    pub(super) lib: String,
    /// The declarations the entry library lists, as (directory, name). A declaration an entry
    /// library re-exports from another library page is listed here, so it belongs to the entry.
    pub(super) exported: BTreeSet<(String, String)>,
}

/// Appends `v` to the array under `key` of `o`, creating the array when it is absent.
pub(super) fn arr(o: &mut Obj, key: &str, v: Obj) {
    let slot = o.entry(key.to_string()).or_insert_with(|| json!([]));
    if let Some(a) = slot.as_array_mut() {
        a.push(Value::Object(v));
    }
}
