//! The `UNCONDITIONALLY_SEALED_TRAIT_BECAME_UNSEALED` rule: the Rust breakage check for
//! `unconditionally_sealed_trait_became_unsealed`.

use super::*;

/// cargo unconditionally_sealed_trait_became_unsealed (PROXY): a trait lost a crate-path supertrait
/// whose name has no symbol in the old snapshot.
pub(crate) fn unconditionally_sealed_trait_became_unsealed(old: &Side, new: &Side) -> Vec<Hit> {
    let mut hits = Vec::new();
    for (o, n) in pairs_of(old, new, &["trait"]) {
        let kept = last_segments(&n.related("extends"));
        for text in o.related("extends") {
            let name = last_segment(text);
            if is_crate_path(text) && !old.names.contains(name) && !kept.contains(name) {
                hits.push(hit(n, &n.qualified, text.to_string()));
            }
        }
    }
    hits
}
