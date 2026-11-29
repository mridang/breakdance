//! Rustdoc JSON conversion of keep_snapshot_level.

use crate::model::Symbol;
use serde_json::{Value, json};

use super::*;

impl Ctx<'_> {
    /// The model has no snapshot-level `ext`, so the crate root carries what belongs to the whole
    /// dump: `target`, `paths`, `external_crates` and every index item no symbol stores itself
    /// (impl blocks folded into `trait_impls`, hidden or unreachable items), each as written.
    pub(crate) fn keep_snapshot_level(
        &self,
        top: &serde_json::Map<String, Value>,
        symbols: &mut [Symbol],
    ) {
        let Some(root) = symbols
            .iter_mut()
            .find(|s| s.ext.get("rust_kind") == Some(&json!("crate")))
        else {
            return;
        };
        for (key, field) in [
            ("rustdoc_target", "target"),
            ("rustdoc_paths", "paths"),
            ("rustdoc_external_crates", "external_crates"),
        ] {
            if let Some(v) = top.get(field).filter(|v| !v.is_null()) {
                root.ext.insert(key.into(), v.clone());
            }
        }
        let emitted = self.emitted.borrow();
        let rest: serde_json::Map<String, Value> = self
            .index
            .iter()
            .filter(|(id, _)| !emitted.contains(id))
            .map(|(id, v)| (id.to_string(), (*v).clone()))
            .collect();
        if !rest.is_empty() {
            root.ext
                .insert("rustdoc_index_unstored".into(), Value::Object(rest));
        }
    }
}
