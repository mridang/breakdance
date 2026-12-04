//! The one place a symbol's Rust extras become JSON: `Symbol::ext`.

use super::model::{Extras, TraitImpl};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// What the rendered HTML cannot give. Recorded on the crate root as `ext["html_gaps"]`.
const HTML_GAPS: &[&str] = &[
    "doc(hidden) items are not rendered",
    "derives appear as plain trait implementations with no derive marker",
    "trait implementations of a local trait for foreign types are only in the trait's JavaScript \
    data",
    "cfg features appear only as the rendered portability note (ext portability)",
    "`pub use x as _` re-exports are not rendered",
];

impl Extras {
    /// The symbol's `ext` map. Keys appear only when they carry something.
    pub(crate) fn ext(&self) -> BTreeMap<String, Value> {
        let entries: Vec<Option<(&str, Value)>> = vec![
            self.portability.as_ref().map(|p| ("portability", json!(p))),
            self.stripped
                .fields
                .then(|| ("has_stripped_fields", json!(true))),
            self.stripped
                .variants
                .then(|| ("has_stripped_variants", json!(true))),
            (!self.stripped.positions.is_empty())
                .then(|| ("stripped_positions", json!(self.stripped.positions))),
            self.self_param.as_ref().map(|r| {
                (
                    "self_receiver",
                    json!({ "kind": r.kind.as_str(), "text": r.text }),
                )
            }),
            self.impl_scope.as_ref().map(|i| ("impl_for", json!(i.ty))),
            self.impl_scope
                .as_ref()
                .filter(|i| !i.generics.is_empty())
                .map(|i| ("impl_generics", json!(i.generics))),
            self.impl_scope
                .as_ref()
                .filter(|i| !i.wheres.is_empty())
                .map(|i| ("impl_where", json!(i.wheres))),
            (!self.trait_impls.is_empty()).then(|| {
                (
                    "trait_impls",
                    Value::Array(self.trait_impls.iter().map(trait_impl_json).collect()),
                )
            }),
            (!self.auto_traits.is_empty()).then(|| ("auto_traits", json!(self.auto_traits))),
            (!self.blanket_impls.is_empty()).then(|| ("blanket_impls", json!(self.blanket_impls))),
            (!self.const_params.is_empty()).then(|| {
                (
                    "const_params",
                    Value::Object(
                        self.const_params
                            .iter()
                            .map(|(n, t)| (n.clone(), json!(t)))
                            .collect(),
                    ),
                )
            }),
            (!self.where_rest.is_empty()).then(|| ("where", json!(self.where_rest))),
            self.assoc_bounds
                .as_ref()
                .map(|b| ("assoc_bounds", json!(b))),
            self.struct_kind.map(|k| ("struct_kind", json!(k))),
            self.dyn_compatible.map(|d| ("dyn_compatible", json!(d))),
            self.crate_version
                .as_ref()
                .map(|v| ("crate_version", json!(v))),
            self.html_gaps.then(|| ("html_gaps", json!(HTML_GAPS))),
            self.rust_kind.map(|k| ("rust_kind", json!(k))),
            self.reexport_of.as_ref().map(|t| ("reexport_of", json!(t))),
            (!self.reexported_as.is_empty()).then(|| ("reexported_as", json!(self.reexported_as))),
        ];
        entries
            .into_iter()
            .flatten()
            .map(|(key, value)| (key.to_string(), value))
            .collect()
    }
}

/// One trait implementation as the `trait_impls` list writes it.
fn trait_impl_json(t: &TraitImpl) -> Value {
    json!({
        "trait": t.trait_text,
        "generics": t.generics,
        "where": t.wheres,
        "items": t.items,
    })
}
