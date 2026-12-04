//! The `TRAIT_NEWLY_SEALED` rule: the Rust breakage check for `trait_newly_sealed`.

use super::*;

/// cargo trait_newly_sealed (PROXY): an added supertrait written as a crate path whose name has no
/// symbol in the new snapshot. The adapter does not emit private-in-public traits such as `Sealed`.
pub(crate) fn trait_newly_sealed(old: &Side, new: &Side) -> Vec<Hit> {
    let mut hits = Vec::new();
    for (o, n) in pairs_of(old, new, &["trait"]) {
        let before = last_segments(&o.related("extends"));
        for text in n.related("extends") {
            let name = last_segment(text);
            if !before.contains(name) && is_crate_path(text) && !new.names.contains(name) {
                hits.push(hit(n, &n.qualified, text.to_string()));
            }
        }
    }
    hits
}
