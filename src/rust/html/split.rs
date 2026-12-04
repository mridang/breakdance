//! Moves a symbol's Rust-specific fields into a typed signature and back.

use super::*;
use crate::model::{Symbol, Visibility};
use serde_json::{Value, json};

/// The shared fields an entry holds for a symbol.
pub(crate) struct Shared {
    pub(crate) path: String,
    pub(crate) name: String,
    pub(crate) labels: Vec<String>,
    pub(crate) docs: Option<String>,
}

fn flag(s: &mut Symbol, key: &str) -> bool {
    s.ext.remove(key).is_some()
}

fn text(s: &mut Symbol, key: &str) -> Option<String> {
    match s.ext.remove(key) {
        Some(Value::String(t)) => Some(t),
        _ => None,
    }
}

impl RustSig {
    /// The signature of a symbol whose shared fields the entry already holds.
    pub(crate) fn of_symbol(mut s: Symbol) -> Self {
        let positions = match s.ext.remove("stripped_positions") {
            Some(Value::Array(a)) => a
                .iter()
                .filter_map(|v| v.as_u64())
                .map(|n| n as usize)
                .collect(),
            _ => vec![],
        };
        let mut sig = Self {
            visibility: Some(s.visibility),
            deprecation: s.deprecated.take(),
            internal: s.internal,
            attributes: std::mem::take(&mut s.annotations)
                .into_iter()
                .map(Attribute::parse)
                .collect(),
            portability: text(&mut s, "portability"),
            stripped: Stripped {
                fields: flag(&mut s, "has_stripped_fields"),
                variants: flag(&mut s, "has_stripped_variants"),
                positions,
            },
            dyn_compatible: s.ext.remove("dyn_compatible").and_then(|v| v.as_bool()),
            crate_version: text(&mut s, "crate_version"),
            ..Self::default()
        };
        s.id = String::new();
        s.name = String::new();
        sig.rest = Some(s);
        sig
    }

    /// The symbol this signature and the entry's shared fields read as.
    pub(crate) fn into_symbol(self, shared: Shared) -> Option<Symbol> {
        let mut s = self.rest?;
        s.id = shared.path;
        s.name = shared.name;
        s.modifiers = shared.labels;
        s.docs = shared.docs;
        s.visibility = self.visibility.unwrap_or(Visibility::Unknown);
        s.deprecated = self.deprecation;
        s.internal = self.internal;
        s.annotations = self.attributes.into_iter().map(Attribute::text).collect();
        let mut put = |k: &str, v: Value| s.ext.insert(k.into(), v);
        if let Some(p) = self.portability {
            put("portability", json!(p));
        }
        if self.stripped.fields {
            put("has_stripped_fields", json!(true));
        }
        if self.stripped.variants {
            put("has_stripped_variants", json!(true));
        }
        if !self.stripped.positions.is_empty() {
            put("stripped_positions", json!(self.stripped.positions));
        }
        if let Some(d) = self.dyn_compatible {
            put("dyn_compatible", json!(d));
        }
        if let Some(v) = self.crate_version {
            put("crate_version", json!(v));
        }
        Some(s)
    }
}

#[cfg(test)]
#[path = "split.test.rs"]
mod tests;
