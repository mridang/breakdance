//! The `VISIBILITY_NARROWED` rule: the Rust breakage check for `visibility_narrowed`.

use super::*;

/// A public item that the new snapshot makes crate-visible only (`pub` to `pub(crate)`).
pub(crate) fn visibility_narrowed(old: &Side, new: &Side) -> Vec<Hit> {
    old.symbols
        .iter()
        .filter(|o| old.public.contains(&o.qualified) && new.internal.contains(&o.qualified))
        .filter_map(|o| new.get(&o.qualified))
        .map(|n| hit(n, &n.qualified, "pub(crate)".to_string()))
        .collect()
}
