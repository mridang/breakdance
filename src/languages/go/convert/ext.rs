//! The one place the Go adapter writes a symbol's extension map. The map holds JSON values of the
//! shared model, so every value the adapter stores there is built in this file.

use crate::languages::go::dump::NamedSpec;
use crate::model::Symbol;
use serde_json::{Value, json};

/// The Go-specific facts a symbol keeps in its extension map.
pub trait Facts {
    /// Stores `true` under the key.
    fn flag(&mut self, key: &str);
    /// Stores the text under the key, replacing any value already there.
    fn text(&mut self, key: &str, value: &str);
    /// Stores the text under the key when it is not empty and the key is not yet set.
    fn keep(&mut self, key: &str, value: &str);
    /// Stores the results under `results`, each with its type and, when it has one, its name.
    fn results(&mut self, results: &[NamedSpec]);
}

impl Facts for Symbol {
    fn flag(&mut self, key: &str) {
        self.ext.insert(key.into(), json!(true));
    }

    fn text(&mut self, key: &str, value: &str) {
        self.ext.insert(key.into(), json!(value));
    }

    fn keep(&mut self, key: &str, value: &str) {
        if !value.is_empty() {
            self.ext
                .entry(key.to_string())
                .or_insert_with(|| json!(value));
        }
    }

    fn results(&mut self, results: &[NamedSpec]) {
        let rs: Vec<Value> = results
            .iter()
            .map(|r| {
                if r.name.is_empty() {
                    json!({"type": r.ty})
                } else {
                    json!({"name": r.name, "type": r.ty})
                }
            })
            .collect();
        self.ext.insert("results".into(), Value::Array(rs));
    }
}
