//! The PHP rule TYPE_SUPERTYPE_REMOVED: A class-like type loses a direct or inherited ancestor.

use super::prelude::*;

/// A class, interface or trait loses an ancestor it had in the old snapshot, direct or inherited.
///
/// Example: `class A extends B` becomes `class A`, so `A` no longer has `B` as an ancestor.
///
/// Breaks users because code that relies on `A instanceof B`, or on the methods `B` supplies, stops
/// compiling or behaving the same.
///
/// Exceptions: an ancestor that is still reachable through another path is not reported.
pub struct TypeSupertypeRemoved;

impl Compare for TypeSupertypeRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "TYPE_SUPERTYPE_REMOVED",
        severity: Severity::Breaking,
        category: Category::Supertype,
        message: "{symbol} no longer has the ancestor {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).hits(|pair| {
            let name = pair.old.qualified();
            let after = change.new().ancestors(name);
            let before = change.old().ancestors(name);
            if PhpChange::is_any(pair.old, &CLASS_LIKE) {
                before.difference(&after).cloned().collect()
            } else {
                Vec::new()
            }
        })
    }
}
