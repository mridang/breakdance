//! Static rules: a member gains or loses `static`, so the way callers reach it changes.

use super::hit::{Hit, hit};
use super::macros::ts_rule;
use super::pairs::{grouped, is_member_group};
use super::side::Side;

/// The instance members that gain `static` on the new side.
fn member_became_static(old: &Side, new: &Side) -> Vec<Hit> {
    grouped(old, new)
        .into_iter()
        .filter(|(o, n, go, gn)| {
            is_member_group(*go) && is_member_group(*gn) && n.is_static && !o.is_static
        })
        .map(|(_, n, _, _)| hit(n, ""))
        .collect()
}

/// The static members that lose `static` on the new side.
fn member_became_instance(old: &Side, new: &Side) -> Vec<Hit> {
    grouped(old, new)
        .into_iter()
        .filter(|(o, n, go, gn)| {
            is_member_group(*go) && is_member_group(*gn) && o.is_static && !n.is_static
        })
        .map(|(_, n, _, _)| hit(n, ""))
        .collect()
}

ts_rule!(
    /// MEMBER_BECAME_STATIC: an instance member gains `static`.
    ///
    /// Example: old `  greet(): string`, new `  static greet(): string`.
    /// Why: `obj.greet()` stops compiling.
    /// Exceptions: members that are static on both sides, and kinds other than callables and
    /// properties.
    MemberBecameStatic,
    "MEMBER_BECAME_STATIC",
    "{symbol} became static",
    member_became_static
);

ts_rule!(
    /// MEMBER_BECAME_INSTANCE: a static member loses `static`.
    ///
    /// Example: old `  static greet(): string`, new `  greet(): string`.
    /// Why: `Client.greet()` stops compiling.
    /// Exceptions: members that are instance members on both sides, and kinds other than callables
    /// and properties.
    MemberBecameInstance,
    "MEMBER_BECAME_INSTANCE",
    "{symbol} became an instance member",
    member_became_instance
);
