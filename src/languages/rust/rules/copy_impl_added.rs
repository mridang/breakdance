//! The `COPY_IMPL_ADDED` rule: the Rust breakage check for `copy_impl_added`.

use super::*;

/// cargo copy_impl_added: a struct, enum or union started implementing Copy.
pub(crate) fn copy_impl_added(old: &Side, new: &Side) -> Vec<Hit> {
    let mut hits = Vec::new();
    for (o, n) in pairs_of(old, new, &["struct", "enum", "union"]) {
        let before = last_segments(&o.related("implements"));
        for text in n.related("implements") {
            if last_segment(text) == "Copy" && !before.contains("Copy") {
                hits.push(hit(n, &n.qualified, text.to_string()));
            }
        }
    }
    hits
}
