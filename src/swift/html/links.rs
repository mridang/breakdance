//! The relationships of one DocC page: its membership, its requirement and its supertype links.

use super::page::Page;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// The synthetic identifier of a page, `html:<key>`, which stands in for a USR.
pub(super) fn usr(key: &str) -> String {
    format!("html:{key}")
}

/// The relationships of one page: membership in its parent, its requirement kind, and its
/// supertypes. A supertype link that resolves to an input page targets it, and the rest keep the
/// text as a fallback.
pub(super) fn relationships(
    key: &str,
    p: &Page,
    by_url: &BTreeMap<String, String>,
    symbol_keys: &BTreeSet<&String>,
) -> Vec<Value> {
    let mut rels = Vec::new();
    if p.path.len() > 2 {
        let parent = p.path[..p.path.len() - 1].join("/");
        if symbol_keys.contains(&parent) {
            rels.push(json!({"kind": "memberOf", "source": usr(key), "target": usr(&parent)}));
            if let Some(req) = p.requirement {
                rels.push(json!({"kind": req, "source": usr(key), "target": usr(&parent)}));
            }
        }
    }
    for (rel, link, text) in &p.supers {
        let resolved = link.as_ref().and_then(|l| by_url.get(l));
        match resolved {
            Some(target) => {
                rels.push(json!({"kind": rel, "source": usr(key), "target": usr(target)}))
            }
            None => rels.push(json!({
                "kind": rel, "source": usr(key), "target": usr(text), "targetFallback": text
            })),
        }
    }
    rels
}
