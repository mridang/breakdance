//! The `TRAIT_METHOD_ADDED` rule: the Rust breakage check for `trait_method_added`.

use super::*;

/// cargo trait_method_added: a method was added to a public trait without a default body.
pub(crate) fn trait_method_added(old: &Side, new: &Side) -> Vec<Hit> {
    members_of_pairs(old, new, &["trait"])
        .into_iter()
        .filter(|(_, _, m)| {
            m.is_callable() && !old.index.contains_key(&m.qualified) && !m.has("default")
        })
        .map(|(_, n, m)| hit(m, &n.qualified, m.name.clone()))
        .collect()
}
