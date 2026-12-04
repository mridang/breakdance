//! The `SUPERTRAIT_REMOVED` rule: the Rust breakage check for `supertrait_removed`.

use super::*;

/// A public trait that lost a supertrait it had.
pub(crate) fn supertrait_removed(old: &Side, new: &Side) -> Vec<Hit> {
    let mut hits = Vec::new();
    for (o, n) in pairs_of(old, new, &["trait"]) {
        let after = last_segments(&n.related("extends"));
        for text in o.related("extends") {
            if !after.contains(last_segment(text)) {
                hits.push(hit(n, &n.qualified, text.to_string()));
            }
        }
    }
    hits
}
