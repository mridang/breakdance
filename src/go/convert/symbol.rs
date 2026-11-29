//! Helpers that build the common symbol fields and map visibility and type parameters.

use super::context::ConvertContext;
use super::type_ref::type_ref;
use crate::go::dump::NamedSpec;
use crate::model::*;

/// Stores a non-empty value under the key in the symbol's extension map.
pub fn keep(s: &mut Symbol, key: &str, v: &str) {
    if !v.is_empty() {
        s.ext
            .entry(key.to_string())
            .or_insert_with(|| serde_json::json!(v));
    }
}

/// Maps a dump visibility word to a model visibility, defaulting to public.
pub fn vis(v: &str) -> Visibility {
    match v {
        "private" => Visibility::Private,
        "internal" => Visibility::Internal,
        _ => Visibility::Public,
    }
}

/// Builds a symbol with its identity, parent, documentation and deprecation filled in.
pub fn base(
    id: &str,
    kind: Kind,
    name: &str,
    parent: Option<&str>,
    doc: &str,
    dep: &str,
) -> Symbol {
    let mut s = Symbol::new(id, kind, name);
    s.parent = parent.map(String::from);
    s.visibility = Visibility::Public;
    if !doc.trim().is_empty() {
        s.docs = Some(doc.trim_end().to_string());
    }
    let msg = if dep.is_empty() {
        deprecated_from_doc(doc)
    } else {
        Some(dep.to_string())
    };
    if let Some(m) = msg {
        s.deprecated = Some(Deprecation {
            message: if m.is_empty() { None } else { Some(m) },
            since: None,
            for_removal: false,
        });
    }
    s
}

fn deprecated_from_doc(doc: &str) -> Option<String> {
    doc.split("\n\n")
        .map(str::trim)
        .find_map(|p| p.strip_prefix("Deprecated:").map(|r| r.trim().to_string()))
}

/// Converts dump type parameters into model type parameters with their bounds.
pub fn type_params(cx: &ConvertContext<'_>, ps: &[NamedSpec]) -> Vec<TypeParam> {
    ps.iter()
        .map(|p| TypeParam {
            name: p.name.clone(),
            bounds: crate::go::text::split_top(&p.ty, '|')
                .into_iter()
                .map(|b| type_ref(cx, &b))
                .collect(),
            variance: None,
            default: None,
        })
        .collect()
}
