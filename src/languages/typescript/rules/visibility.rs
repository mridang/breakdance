//! Visibility rule: a public member that becomes protected, private or otherwise not public.

use super::hit::{Hit, hit};
use super::macros::ts_rule;
use super::pairs::paired;
use super::side::Side;
use crate::ir::vocab::Visibility;

/// The paired members that are no longer public on the new side.
fn visibility_narrowed(old: &Side, new: &Side) -> Vec<Hit> {
    paired(old, new)
        .into_iter()
        .filter(|(_, n)| n.row.visibility != Some(Visibility::Public))
        .map(|(_, n)| hit(n, format!("public -> {}", n.row.source_visibility)))
        .collect()
}

ts_rule!(
    /// OBJECT_VISIBILITY_NARROWED: a public member becomes protected or private.
    ///
    /// Example: old `  greet(name: string): string` in a class, new `  private greet(name: string):
    /// string`.
    /// Why: callers outside the class that used the member stop compiling.
    /// Exceptions: a member that stays public, and a member that is public only through an ancestor
    /// that is not public on both sides.
    ObjectVisibilityNarrowed,
    "OBJECT_VISIBILITY_NARROWED",
    "{kind} {symbol} narrowed from {detail}",
    visibility_narrowed
);
