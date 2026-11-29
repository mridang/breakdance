//! The `DERIVE_TRAIT_IMPL_REMOVED` rule: the Rust breakage check for `derive_trait_impl_removed`.

use super::*;

/// cargo derive_trait_impl_removed (PROXY): a type stopped implementing a derivable std trait.
pub(crate) fn derive_trait_impl_removed(old: &Side, new: &Side) -> Vec<Hit> {
    let mut hits = Vec::new();
    for (o, n) in pairs_of(old, new, &["struct", "enum", "union"]) {
        let kept = last_segments(&n.related("implements"));
        for text in o.related("implements") {
            let name = last_segment(text);
            if DERIVABLE.contains(&name) && !kept.contains(name) {
                hits.push(hit(n, &n.qualified, text.to_string()));
            }
        }
    }
    hits
}
