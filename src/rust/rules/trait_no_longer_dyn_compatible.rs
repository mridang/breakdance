//! The `TRAIT_NO_LONGER_DYN_COMPATIBLE` rule: the Rust breakage check for
//! `trait_no_longer_dyn_compatible`.

use super::*;

/// cargo trait_no_longer_dyn_compatible: `ext.dyn_compatible` went from true to false.
pub(crate) fn trait_no_longer_dyn_compatible(old: &Side, new: &Side) -> Vec<Hit> {
    pairs_of(old, new, &["trait"])
        .into_iter()
        .filter(|(o, n)| {
            o.attr("ext.dyn_compatible") == Some("true")
                && n.attr("ext.dyn_compatible") == Some("false")
        })
        .map(|(_, n)| hit(n, &n.qualified, "no longer dyn compatible".into()))
        .collect()
}
