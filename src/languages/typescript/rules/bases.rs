//! Base-type rule: a class or interface that stops extending or implementing a type it had.

use super::group::Group;
use super::hit::{Hit, hit};
use super::macros::ts_rule;
use super::pairs::grouped;
use super::side::Side;

/// The bases the old class or interface had that the new one no longer lists.
fn removed_base(old: &Side, new: &Side) -> Vec<Hit> {
    grouped(old, new)
        .into_iter()
        .filter(|(_, _, go, _)| matches!(go, Group::Class | Group::Interface))
        .flat_map(|(o, n, _, _)| {
            o.bases
                .iter()
                .filter(|base| !n.bases.contains(base))
                .map(|base| hit(n, base.clone()))
                .collect::<Vec<_>>()
        })
        .collect()
}

ts_rule!(
    /// CLASS_REMOVED_BASE: a class or interface stops extending or implementing a type.
    ///
    /// Example: old `class Store extends Base {}`, new `class Store {}`.
    /// Why: code that assigns a `Store` to a `Base`, or relies on its members, stops compiling.
    /// Exceptions: a base that is still listed, even under a different spelling that resolves to
    /// the same target name.
    ClassRemovedBase,
    "CLASS_REMOVED_BASE",
    "{symbol} no longer extends or implements {detail}",
    removed_base
);
