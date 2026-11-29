//! Rules for public objects that disappear, change kind, or change a constant's value.

use super::hit::{Hit, hit, public_pairs};
use super::side::Side;

pub(crate) fn object_removed(old: &Side, new: &Side) -> Vec<Hit> {
    old.symbols
        .iter()
        .filter(|s| old.public.contains(&s.qualified) && !new.index.contains_key(&s.qualified))
        .map(|s| hit(s, s, String::new()))
        .collect()
}

pub(crate) fn object_changed_kind(old: &Side, new: &Side) -> Vec<Hit> {
    public_pairs(old, new)
        .into_iter()
        .filter(|(o, n)| o.source_kind != n.source_kind)
        .map(|(o, n)| {
            let detail = format!("{} -> {}", o.source_kind, n.source_kind);
            hit(n, n, detail)
        })
        .collect()
}

pub(crate) fn constant_value_changed(old: &Side, new: &Side) -> Vec<Hit> {
    public_pairs(old, new)
        .into_iter()
        .filter(|(o, n)| {
            o.source_kind == "constant"
                && n.source_kind == "constant"
                && matches!((&o.value, &n.value), (Some(ov), Some(nv)) if ov != nv)
        })
        .map(|(o, n)| {
            let detail = format!(
                "{} -> {}",
                o.value.as_deref().unwrap_or(""),
                n.value.as_deref().unwrap_or("")
            );
            hit(n, n, detail)
        })
        .collect()
}
