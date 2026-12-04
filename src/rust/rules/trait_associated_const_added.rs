//! The `TRAIT_ASSOCIATED_CONST_ADDED` rule: the Rust breakage check for
//! `trait_associated_const_added`.

use super::*;

/// cargo trait_associated_const_added: a constant was added to a public trait with no default.
pub(crate) fn trait_associated_const_added(old: &Side, new: &Side) -> Vec<Hit> {
    members_of_pairs(old, new, &["trait"])
        .into_iter()
        .filter(|(_, _, m)| {
            m.source_kind == "constant"
                && !old.index.contains_key(&m.qualified)
                && m.value.is_none()
        })
        .map(|(_, n, m)| hit(m, &n.qualified, m.name.clone()))
        .collect()
}
