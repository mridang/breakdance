//! Rustdoc JSON conversion of render_where, render_repr, keep_raw.

use crate::model::Symbol;
use serde_json::Value;

use super::*;

impl Ctx<'_> {
    pub(crate) fn render_where(&self, g: &Value) -> Vec<String> {
        let mut out = vec![];
        for pr in g["where_predicates"].as_array().into_iter().flatten() {
            match tagged(pr) {
                Some(("bound_predicate", v)) => out.push(format!(
                    "{}{}: {}",
                    self.render_hrtb(&v["generic_params"]),
                    self.render_type(&v["type"]),
                    self.render_bounds(&v["bounds"])
                )),
                Some(("lifetime_predicate", v)) => {
                    let o: Vec<&str> = v["outlives"]
                        .as_array()
                        .map(|a| a.iter().map(st).collect())
                        .unwrap_or_default();
                    out.push(format!("{}: {}", st(&v["lifetime"]), o.join(" + ")));
                }
                Some(("eq_predicate", v)) => out.push(format!(
                    "{} == {}",
                    self.render_type(&v["lhs"]),
                    self.render_term(&v["rhs"])
                )),
                _ => {}
            }
        }
        out
    }
}

pub(crate) fn render_repr(r: &Value) -> String {
    let mut parts = vec![];
    match st(&r["kind"]) {
        "c" => parts.push("C".to_string()),
        "transparent" => parts.push("transparent".to_string()),
        "simd" => parts.push("simd".to_string()),
        _ => {}
    }
    if let Some(i) = r["int"].as_str() {
        parts.push(i.to_string());
    }
    if let Some(p) = r["packed"].as_u64() {
        parts.push(format!("packed({p})"));
    }
    if let Some(a) = r["align"].as_u64() {
        parts.push(format!("align({a})"));
    }
    if parts.is_empty() {
        parts.push("Rust".into());
    }
    format!("repr({})", parts.join(", "))
}

impl Ctx<'_> {
    /// Keeps the item exactly as rustdoc wrote it (ids, spans, flags the model has no slot for).
    pub(crate) fn keep_raw(&self, item: &Value, s: &mut Symbol) {
        if let Some(id) = item["id"].as_u64() {
            self.emitted.borrow_mut().insert(id);
        }
        s.ext.insert("rustdoc_item".into(), item.clone());
    }
}
