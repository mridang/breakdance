//! The one place a symbol's Rust extras become JSON: `Symbol::ext`.

use super::extras::{Extras, HTML_GAPS};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

impl Extras {
    /// The symbol's `ext` map. Keys appear only when they carry something.
    pub(crate) fn ext(&self) -> BTreeMap<String, Value> {
        let mut m: BTreeMap<String, Value> = BTreeMap::new();
        if let Some(p) = &self.portability {
            m.insert("portability".into(), json!(p));
        }
        if self.stripped.fields {
            m.insert("has_stripped_fields".into(), json!(true));
        }
        if self.stripped.variants {
            m.insert("has_stripped_variants".into(), json!(true));
        }
        if !self.stripped.positions.is_empty() {
            m.insert("stripped_positions".into(), json!(self.stripped.positions));
        }
        if let Some(r) = &self.self_param {
            m.insert(
                "self_receiver".into(),
                json!({ "kind": r.kind.as_str(), "text": r.text }),
            );
        }
        if let Some(i) = &self.impl_scope {
            m.insert("impl_for".into(), json!(i.ty));
            if !i.generics.is_empty() {
                m.insert("impl_generics".into(), json!(i.generics));
            }
            if !i.wheres.is_empty() {
                m.insert("impl_where".into(), json!(i.wheres));
            }
        }
        if !self.trait_impls.is_empty() {
            let list: Vec<Value> = self
                .trait_impls
                .iter()
                .map(|t| {
                    json!({
                        "trait": t.trait_text,
                        "generics": t.generics,
                        "where": t.wheres,
                        "items": t.items,
                    })
                })
                .collect();
            m.insert("trait_impls".into(), Value::Array(list));
        }
        if !self.auto_traits.is_empty() {
            m.insert("auto_traits".into(), json!(self.auto_traits));
        }
        if !self.blanket_impls.is_empty() {
            m.insert("blanket_impls".into(), json!(self.blanket_impls));
        }
        if !self.const_params.is_empty() {
            let consts: Map<String, Value> = self
                .const_params
                .iter()
                .map(|(n, t)| (n.clone(), json!(t)))
                .collect();
            m.insert("const_params".into(), Value::Object(consts));
        }
        if !self.where_rest.is_empty() {
            m.insert("where".into(), json!(self.where_rest));
        }
        if let Some(b) = &self.assoc_bounds {
            m.insert("assoc_bounds".into(), json!(b));
        }
        if let Some(k) = self.struct_kind {
            m.insert("struct_kind".into(), json!(k));
        }
        if let Some(d) = self.dyn_compatible {
            m.insert("dyn_compatible".into(), json!(d));
        }
        if let Some(v) = &self.crate_version {
            m.insert("crate_version".into(), json!(v));
        }
        if self.html_gaps {
            m.insert("html_gaps".into(), json!(HTML_GAPS));
        }
        if let Some(k) = self.rust_kind {
            m.insert("rust_kind".into(), json!(k));
        }
        if let Some(t) = &self.reexport_of {
            m.insert("reexport_of".into(), json!(t));
        }
        if !self.reexported_as.is_empty() {
            m.insert("reexported_as".into(), json!(self.reexported_as));
        }
        m
    }
}
