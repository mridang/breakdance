//! The package symbol of a dump, and the libraries its referenced types come from.

use super::helpers::Obj;
use crate::model::*;
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// The libraries each referenced type name is declared in, from the dump's `referencedTypes`.
pub(super) fn referenced_libs(root: &Obj) -> BTreeMap<String, Vec<String>> {
    root.get("referencedTypes")
        .and_then(Value::as_object)
        .map(|m| {
            m.iter()
                .map(|(name, libs)| {
                    let libs = libs
                        .as_array()
                        .map(|a| {
                            a.iter()
                                .filter_map(|x| x.as_str().map(String::from))
                                .collect()
                        })
                        .unwrap_or_default();
                    (name.clone(), libs)
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The package symbol, which carries the entry library, its exports and the referenced types.
pub(super) fn package_symbol(root: &Obj, package: &str, entry: &str, prefix: &str) -> Symbol {
    let mut pkg = Symbol::new(prefix.to_string(), Kind::Package, package);
    pkg.visibility = Visibility::Public;
    pkg.ext.insert("entry".into(), json!(entry));
    pkg.ext.insert(
        "exports".into(),
        root.get("exports").cloned().unwrap_or(json!([])),
    );
    if let Some(rt) = root.get("referencedTypes") {
        pkg.ext.insert("referencedTypes".into(), rt.clone());
    }
    pkg
}
