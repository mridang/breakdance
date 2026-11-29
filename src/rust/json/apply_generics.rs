//! Rustdoc JSON conversion of apply_generics, render_generics_decl.

use crate::model::Symbol;
use serde_json::{Value, json};

use super::*;

impl Ctx<'_> {
    pub(crate) fn apply_generics(&self, sym: &mut Symbol, g: &Value) {
        let out = self.convert_generics(g);
        sym.type_params = out.params;
        if !out.where_rest.is_empty() {
            sym.ext.insert("where".into(), json!(out.where_rest));
        }
        if !out.consts.is_empty() {
            sym.ext.insert("const_params".into(), json!(out.consts));
        }
    }

    /// `<T: Copy, 'a, const N: usize>` as written, for impl blocks.
    pub(crate) fn render_generics_decl(&self, g: &Value) -> String {
        let mut parts = vec![];
        for p in g["params"].as_array().into_iter().flatten() {
            let name = st(&p["name"]);
            match tagged(&p["kind"]) {
                Some(("lifetime", v)) => {
                    let o: Vec<&str> = v["outlives"]
                        .as_array()
                        .map(|a| a.iter().map(st).collect())
                        .unwrap_or_default();
                    parts.push(if o.is_empty() {
                        name.to_string()
                    } else {
                        format!("{name}: {}", o.join(" + "))
                    });
                }
                Some(("type", v)) => {
                    if v["is_synthetic"].as_bool() == Some(true) {
                        continue;
                    }
                    let mut s = name.to_string();
                    let b = self.render_bounds(&v["bounds"]);
                    if !b.is_empty() {
                        s.push_str(&format!(": {b}"));
                    }
                    if !v["default"].is_null() {
                        s.push_str(&format!(" = {}", self.render_type(&v["default"])));
                    }
                    parts.push(s);
                }
                Some(("const", v)) => {
                    let mut s = format!("const {name}: {}", self.render_type(&v["type"]));
                    if let Some(d) = v["default"].as_str() {
                        s.push_str(&format!(" = {d}"));
                    }
                    parts.push(s);
                }
                _ => {}
            }
        }
        if parts.is_empty() {
            String::new()
        } else {
            format!("<{}>", parts.join(", "))
        }
    }
}
