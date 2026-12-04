//! How a list of YARD tags is written into the extension map: each tag is an object holding the
//! fields it has.

use crate::languages::ruby::dump::Tag;
use serde_json::{Value, json};

/// The tags as the list of objects the map holds: each field is present only when it has a value.
pub(super) fn tag_list(tags: &[Tag]) -> Value {
    Value::Array(
        tags.iter()
            .map(|t| {
                let mut o = serde_json::Map::new();
                if let Some(v) = &t.tag {
                    o.insert("tag".into(), Value::from(v.as_str()));
                }
                if let Some(v) = &t.name {
                    o.insert("name".into(), Value::from(v.as_str()));
                }
                if let Some(v) = &t.types {
                    o.insert("types".into(), json!(v));
                }
                if let Some(v) = &t.text {
                    o.insert("text".into(), Value::from(v.as_str()));
                }
                Value::Object(o)
            })
            .collect(),
    )
}
