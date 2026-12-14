//! TYPE_SUPERTYPE_REMOVED: a class or interface stops extending or implementing a type.

use super::prelude::*;

/// TYPE_SUPERTYPE_REMOVED: a class or interface stops extending or implementing a type.
///
/// Example: old `class Store extends Base {}`, new `class Store {}`.
/// Why: code that assigns a `Store` to a `Base`, or relies on its members, stops compiling.
/// Exceptions: a base that is still listed, even under a different spelling that resolves to the
/// same target name.
pub struct TypeSupertypeRemoved;

impl Compare for TypeSupertypeRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "TYPE_SUPERTYPE_REMOVED",
        severity: Severity::Breaking,
        category: Category::Supertype,
        codes: &[Code::ParentRemoved],
        message: "{symbol} no longer extends or implements {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.grouped_hits(|pair| {
            let typed = pair.old.group().is_some_and(Group::is_class_or_interface);
            let bases = if typed {
                pair.dropped_bases()
            } else {
                Vec::new()
            };
            bases
                .into_iter()
                .map(move |base| pair.new.hit(base).before(base))
        })
    }
}
