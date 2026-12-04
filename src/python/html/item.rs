//! Emits one placed object as its dump node: its kind, name, labels, docstring and the fields its
//! kind carries, with its members keyed by name.

use super::dialect::PySig;
use crate::base::html::Entry;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

/// The dump node for one object. A member name read twice keeps the later entry.
pub(super) fn to_value(e: &Entry<PySig>) -> Value {
    let opt = |v: &Option<String>| v.clone().map(Value::from).unwrap_or(Value::Null);
    let mut m = Map::new();
    m.insert("kind".into(), Value::from(e.kind));
    m.insert("name".into(), Value::from(e.name.as_str()));
    if !e.labels.is_empty() {
        m.insert("labels".into(), Value::from(e.labels.clone()));
    }
    if let Some(d) = &e.docs {
        m.insert("docstring".into(), json!({ "value": d }));
    }
    match e.kind {
        "class" => {
            m.insert("bases".into(), Value::from(e.bases.clone()));
        }
        "function" => {
            let params = e
                .sig
                .params
                .iter()
                .map(|p| {
                    json!({
                        "name": p.name,
                        "kind": p.kind,
                        "annotation": opt(&p.ann),
                        "default": opt(&p.default),
                    })
                })
                .collect();
            m.insert("parameters".into(), Value::Array(params));
            m.insert("returns".into(), opt(&e.sig.returns));
        }
        "attribute" => {
            m.insert("annotation".into(), opt(&e.sig.annotation));
            m.insert("value".into(), opt(&e.sig.value));
        }
        _ => {}
    }
    let members: BTreeMap<&str, &Entry<PySig>> =
        e.members.iter().map(|c| (c.name.as_str(), c)).collect();
    if !members.is_empty() {
        let map: Map<String, Value> = members
            .into_iter()
            .map(|(n, c)| (n.to_string(), to_value(c)))
            .collect();
        m.insert("members".into(), Value::Object(map));
    }
    Value::Object(m)
}
