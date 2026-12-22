//! TYPE_IMPLEMENTS_REMOVED: a class stops listing an interface it implemented.

use super::prelude::*;
use crate::ir::taxonomy::Impact;

/// TYPE_IMPLEMENTS_REMOVED: a class stops listing an interface it implemented.
///
/// Example: old `class Store implements Labelled {}`, new `class Store {}`.
/// Why: the class keeps every member it had, so most code still compiles, but code that relied on
/// the declared contract (a type guard, a mixin, a tool that reads `implements`) may not.
/// Exceptions: an interface that is still listed, and a base the class extends, which
/// TYPE_SUPERTYPE_REMOVED reports.
pub struct ClassImplementsRemoved;

impl Compare for ClassImplementsRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "TYPE_IMPLEMENTS_REMOVED",
        severity: Severity::Review,
        category: Category::Supertype,
        codes: &[Code::ParentRemoved],
        message: "{symbol} no longer implements {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.grouped_hits(|pair| {
            pair.dropped_implements().into_iter().map(move |base| {
                let hit = pair.new.hit(base).before(base);
                hit.impact(Impact::Implementers)
            })
        })
    }
}
