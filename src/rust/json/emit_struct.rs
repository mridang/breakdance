//! Rustdoc JSON conversion of the `emit_struct` item kind.

use crate::model::{Kind, Symbol};
use serde_json::{Value, json};

use super::*;

impl Ctx<'_> {
    /// Builds the symbol of a `struct` item.
    pub(crate) fn emit_struct(
        &self,
        out: &mut Out,
        item: &Value,
        inner: &Value,
        k: &str,
        cid: &String,
        name: &String,
        parent: Option<String>,
    ) -> Symbol {
        let kind = if k == "struct" {
            Kind::Struct
        } else {
            Kind::Union
        };
        let mut s = self.base(item, cid.clone(), kind, &name, parent);
        self.apply_generics(&mut s, &inner["generics"]);
        let mut field_ids: Vec<Option<u64>> = vec![];
        if k == "union" {
            field_ids = inner["fields"]
                .as_array()
                .map(|a| a.iter().map(Value::as_u64).collect())
                .unwrap_or_default();
            if inner["has_stripped_fields"].as_bool() == Some(true) {
                s.ext.insert("has_stripped_fields".into(), json!(true));
            }
        } else if let Some(("plain", p)) = tagged(&inner["kind"]) {
            s.ext.insert("struct_kind".into(), json!("plain"));
            field_ids = p["fields"]
                .as_array()
                .map(|a| a.iter().map(Value::as_u64).collect())
                .unwrap_or_default();
            if p["has_stripped_fields"].as_bool() == Some(true) {
                s.ext.insert("has_stripped_fields".into(), json!(true));
            }
        } else if let Some(("tuple", t)) = tagged(&inner["kind"]) {
            s.ext.insert("struct_kind".into(), json!("tuple"));
            field_ids = t
                .as_array()
                .map(|a| a.iter().map(Value::as_u64).collect())
                .unwrap_or_default();
            let stripped: Vec<usize> = field_ids
                .iter()
                .enumerate()
                .filter(|(_, f)| f.is_none())
                .map(|(i, _)| i)
                .collect();
            if !stripped.is_empty() {
                s.ext.insert("has_stripped_fields".into(), json!(true));
                s.ext.insert("stripped_positions".into(), json!(stripped));
            }
        } else {
            s.ext.insert("struct_kind".into(), json!("unit"));
        }
        let names = self.emit_fields(&field_ids, &cid, out);
        if !names.is_empty() {
            s.ext.insert("fields".into(), json!(names));
        }
        s
    }
}
