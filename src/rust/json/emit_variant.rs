//! Rustdoc JSON conversion of emit_variant.

use crate::model::{Kind, Visibility};
use serde_json::{Value, json};

use super::*;

impl Ctx<'_> {
    pub(crate) fn emit_variant(&self, vid: u64, enum_id: &str, out: &mut Out) -> Option<String> {
        let item = self.index.get(&vid)?;
        let inner = item_kind(item).1;
        let name = st(&item["name"]).to_string();
        let id = format!("{enum_id}::{name}");
        let mut s = self.base(
            item,
            id.clone(),
            Kind::EnumCase,
            &name,
            Some(enum_id.to_string()),
        );
        s.visibility = Visibility::Public;
        let d = &inner["discriminant"];
        if !d.is_null() {
            s.value = d["value"]
                .as_str()
                .or_else(|| d["expr"].as_str())
                .map(String::from);
            if let Some(e) = d["expr"].as_str() {
                s.ext.insert("discriminant_expr".into(), json!(e));
            }
        }
        let fields: Vec<Option<u64>> = match tagged(&inner["kind"]) {
            Some(("tuple", t)) => {
                s.ext.insert("variant_kind".into(), json!("tuple"));
                t.as_array()
                    .map(|a| a.iter().map(Value::as_u64).collect())
                    .unwrap_or_default()
            }
            Some(("struct", p)) => {
                s.ext.insert("variant_kind".into(), json!("struct"));
                p["fields"]
                    .as_array()
                    .map(|a| a.iter().map(Value::as_u64).collect())
                    .unwrap_or_default()
            }
            _ => {
                s.ext.insert("variant_kind".into(), json!("plain"));
                vec![]
            }
        };
        let names = self.emit_fields(&fields, &id, out);
        if !names.is_empty() {
            s.ext.insert("fields".into(), json!(names));
        }
        let aliases = self.reexported_as(vid);
        if !aliases.is_empty() {
            s.ext.insert("reexported_as".into(), json!(aliases));
        }
        out.syms.push(s);
        Some(name)
    }
}
