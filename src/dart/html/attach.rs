//! Puts the annotations and the `factory` keyword that a member's own page declares onto the
//! member.

use super::super::json::Obj;
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// Puts the annotations and the `factory` keyword that a member's own page declares onto the
/// member. Class members are keyed by their class, top-level ones by the library.
pub(super) fn attach_member_source(
    root: &mut Obj,
    src: &BTreeMap<(String, String), (Vec<String>, bool)>,
    lib: &str,
) {
    for list in ["classes", "mixins", "enums", "extensions", "extensionTypes"] {
        let Some(decls) = root.get_mut(list).and_then(Value::as_array_mut) else {
            continue;
        };
        for d in decls.iter_mut() {
            let Some(owner) = d.get("name").and_then(Value::as_str).map(String::from) else {
                continue;
            };
            let Some(d) = d.as_object_mut() else {
                continue;
            };
            for members in ["constructors", "methods", "getters", "setters", "fields"] {
                let Some(ms) = d.get_mut(members).and_then(Value::as_array_mut) else {
                    continue;
                };
                for m in ms.iter_mut() {
                    apply_member_source(m, src, &owner, members == "constructors");
                }
            }
        }
    }
    for members in ["functions", "getters", "setters", "variables"] {
        let Some(ms) = root.get_mut(members).and_then(Value::as_array_mut) else {
            continue;
        };
        for m in ms.iter_mut() {
            apply_member_source(m, src, lib, false);
        }
    }
}

fn apply_member_source(
    m: &mut Value,
    src: &BTreeMap<(String, String), (Vec<String>, bool)>,
    owner: &str,
    ctor: bool,
) {
    let Some(m) = m.as_object_mut() else {
        return;
    };
    let Some(name) = m.get("name").and_then(Value::as_str).map(String::from) else {
        return;
    };
    let Some((anns, factory)) = src.get(&(owner.to_string(), name)) else {
        return;
    };
    if !anns.is_empty() {
        let slot = m.entry("annotations").or_insert_with(|| json!([]));
        if let Some(a) = slot.as_array_mut() {
            for ann in anns {
                if !a.contains(&json!(ann)) {
                    a.push(json!(ann));
                }
            }
        }
    }
    if ctor && *factory {
        m.insert("ctorKind".into(), json!("factory"));
    }
}
