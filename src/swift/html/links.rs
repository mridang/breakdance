//! The relationships of one DocC page: its membership, its requirement and its supertype links.

use super::sig::SwiftSig;
use crate::base::html::Entry;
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
    p: &Entry<SwiftSig>,
    by_url: &BTreeMap<String, String>,
    symbol_keys: &BTreeSet<&String>,
) -> Vec<Value> {
    let mut rels = Vec::new();
    if p.sig.components.len() > 2 {
        let parent = p.sig.components[..p.sig.components.len() - 1].join("/");
        if symbol_keys.contains(&parent) {
            rels.push(json!({"kind": "memberOf", "source": usr(key), "target": usr(&parent)}));
            if let Some(req) = p.sig.requirement {
                rels.push(json!({"kind": req, "source": usr(key), "target": usr(&parent)}));
            }
        }
    }
    for (rel, link, text) in &p.sig.supers {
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
