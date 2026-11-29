//! The `TRAIT_ADDED_SUPERTRAIT` rule: the Rust breakage check for `trait_added_supertrait`.

use super::*;

/// cargo trait_added_supertrait: a public trait that exists on both sides gained a supertrait.
pub(crate) fn trait_added_supertrait(old: &Side, new: &Side) -> Vec<Hit> {
    let mut hits = Vec::new();
    for (o, n) in pairs_of(old, new, &["trait"]) {
        let before = last_segments(&o.related("extends"));
        for text in n.related("extends") {
            if !before.contains(last_segment(text)) {
                hits.push(hit(n, &n.qualified, text.to_string()));
            }
        }
    }
    hits
}
