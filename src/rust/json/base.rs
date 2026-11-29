//! Rustdoc JSON conversion of base.

use crate::model::{Deprecation, Kind, Symbol, Visibility};
use serde_json::Value;

use super::*;

impl Ctx<'_> {
    pub(crate) fn base(
        &self,
        item: &Value,
        id: String,
        kind: Kind,
        name: &str,
        parent: Option<String>,
    ) -> Symbol {
        let mut s = Symbol::new(id, kind, name);
        s.parent = parent;
        self.keep_raw(item, &mut s);
        s.docs = item["docs"].as_str().map(String::from);
        s.visibility = match item["visibility"].clone() {
            Value::String(v) if v == "public" || v == "default" => Visibility::Public,
            Value::String(v) if v == "crate" => Visibility::Internal,
            Value::Object(m) => {
                if let Some(r) = m.get("restricted") {
                    s.ext.insert(
                        "restricted_to".into(),
                        Value::String(st(&r["path"]).to_string()),
                    );
                }
                Visibility::Internal
            }
            _ => Visibility::Unknown,
        };
        if let Some(d) = item.get("deprecation").filter(|d| !d.is_null()) {
            s.deprecated = Some(Deprecation {
                message: d["note"].as_str().map(String::from),
                since: d["since"].as_str().map(String::from),
                for_removal: false,
            });
        }
        for key in ["stability", "const_stability"] {
            if let Some(v) = item.get(key).filter(|v| !v.is_null()) {
                s.ext.insert(key.into(), v.clone());
                if v.to_string().contains("unstable") {
                    s.internal = true;
                }
            }
        }
        if name.starts_with("__") {
            s.internal = true;
        }
        self.apply_attrs(item, &mut s);
        s
    }
}
