//! The PHP rule TYPE_SUPERTYPE_REMOVED: A class-like type loses a direct or inherited ancestor.

use super::prelude::*;
use std::collections::HashSet;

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
        codes: &[Code::ParentRemoved],
        message: "{symbol} no longer has the ancestor {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).hits(|pair| {
            let name = pair.old.qualified();
            if !PhpChange::is_any(pair.old, &CLASS_LIKE) {
                return Vec::new();
            }
            let kept: HashSet<String> = change
                .head()
                .ancestors(name)
                .iter()
                .map(|ancestor| change.head().key_of(ancestor).into_owned())
                .collect();
            change
                .base()
                .ancestors(name)
                .into_iter()
                .filter(|ancestor| !kept.contains(change.base().key_of(ancestor).as_ref()))
                .map(|ancestor| Graded::new(ancestor.clone()).before(ancestor))
                .collect()
        })
    }
}
