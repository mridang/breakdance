//! Rustdoc JSON conversion of the `emit_module` item kind.

use crate::model::{Kind, Symbol};
use serde_json::{Value, json};

use super::*;

impl Ctx<'_> {
    /// Builds the symbol of a `module` item.
    pub(crate) fn emit_module(
        &self,
        id: u64,
        root_id: u64,
        top: &serde_json::Map<String, Value>,
        item: &Value,
        cid: &String,
        name: &String,
        parent: Option<String>,
    ) -> Symbol {
        let mut s = self.base(item, cid.clone(), Kind::Package, &name, parent);
        if id == root_id {
            s.ext.insert("rust_kind".into(), json!("crate"));
            s.ext.insert(
                "crate_version".into(),
                top.get("crate_version").cloned().unwrap_or(Value::Null),
            );
            s.ext.insert(
                "includes_private".into(),
                top.get("includes_private").cloned().unwrap_or(Value::Null),
            );
            if let Some(t) = top.get("target").and_then(|t| t.get("triple")) {
                s.ext.insert("target_triple".into(), t.clone());
            }
        } else {
            s.ext.insert("rust_kind".into(), json!("module"));
        }
        s
    }
}
