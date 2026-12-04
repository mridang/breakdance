//! Files the entries of the Dart dialect back into the dump lists the JSON adapter reads.

use super::super::json::Obj;
use super::context::arr;
use super::entries::{list, section};
use crate::base::html::Entry;
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// The annotations and `factory` flag of each member page, by (owner, name).
pub(super) type MemberSource = BTreeMap<(String, String), (Vec<String>, bool)>;

/// Files one entry into `root`: a declaration with its members under its section, a library member
/// under its list, and a member page into `src`, where the first page of a member wins.
pub(super) fn place(root: &mut Obj, e: Entry<Obj>, src: &mut MemberSource) {
    if e.kind == "member" {
        let owner = e.extra.get("owner").and_then(Value::as_str).unwrap_or("");
        let anns = e
            .extra
            .get("annotations")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|a| a.as_str().map(String::from))
            .collect();
        let factory = e.extra.get("factory") == Some(&json!(true));
        src.entry((owner.to_string(), e.name))
            .or_insert((anns, factory));
    } else if let Some(sec) = section(e.kind) {
        let mut o = e.sig;
        for m in e.members {
            arr(&mut o, list(m.kind), m.sig);
        }
        o.extend(e.extra);
        arr(root, sec, o);
    } else {
        arr(root, list(e.kind), e.sig);
    }
}

#[cfg(test)]
#[path = "assemble.test.rs"]
mod tests;
