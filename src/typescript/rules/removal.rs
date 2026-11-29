//! Removal rules: a public member that disappears from its path, and a member whose group changes.

use super::hit::{Hit, hit};
use super::macros::ts_rule;
use super::pairs::grouped;
use super::side::Side;

/// The public old members whose path has no member in the new snapshot.
fn removed(old: &Side, new: &Side) -> Vec<Hit> {
    old.public_members(new)
        .into_iter()
        .map(|i| &old.members[i])
        .filter(|m| !new.by_path.contains_key(&m.path))
        .map(|m| hit(m, ""))
        .collect()
}

/// The old and new members at one path whose groups differ.
fn changed_kind(old: &Side, new: &Side) -> Vec<Hit> {
    grouped(old, new)
        .into_iter()
        .filter(|(_, _, go, gn)| go != gn)
        .map(|(_, n, go, gn)| hit(n, format!("{} -> {}", go.as_str(), gn.as_str())))
        .collect()
}

ts_rule!(
    /// OBJECT_REMOVED: a public member at a path the old snapshot had is gone from the new one.
    ///
    /// Example: old `export function greet(name: string): string`, new has nothing at `greet`.
    /// Why: every import and call of the removed name stops compiling.
    /// Exceptions: members under a non-public ancestor, and members whose container is not a
    /// container on both sides; a changed signature at the same path is not a removal.
    ObjectRemoved,
    "OBJECT_REMOVED",
    "public {kind} {symbol} was removed",
    removed
);

ts_rule!(
    /// OBJECT_CHANGED_KIND: the same path changes group, for example a class becomes an interface.
    ///
    /// Example: old `export class Client {}`, new `export interface Client {}`.
    /// Why: `new Client()` and `value.method` stop compiling when the name changes what it is.
    /// Exceptions: a change between two kinds in the same group, such as a method and a function.
    ObjectChangedKind,
    "OBJECT_CHANGED_KIND",
    "{symbol} changed from {detail}",
    changed_kind
);
