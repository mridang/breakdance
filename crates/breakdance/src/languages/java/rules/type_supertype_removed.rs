//! The TYPE_SUPERTYPE_REMOVED breakage rule, one of the Java rules over the IR.

use super::prelude::*;
use crate::ir::rules::core::symbol::Symbol;

/// Catches a public type that no longer reaches a direct supertype it had, neither directly nor
/// through a new supertype.
/// Example: `class Circle extends Shape` becomes `class Circle {}`.
/// It breaks users because code that assigns the type to the old supertype stops compiling.
/// Exceptions: a supertype still reached through a new supertype, and a type removed entirely.
pub struct TypeSupertypeRemoved;

impl TypeSupertypeRemoved {
    /// Whether the old symbol names a supertype that the new side no longer reaches, neither
    /// directly nor through one of its new supertypes. The complete comparison asks the same
    /// question of a removed supertype, so both share this check.
    pub(crate) fn drops_a_supertype(change: &Change, old: &Symbol) -> bool {
        let reached = change.new().ancestors(old.qualified());
        old.shape()
            .supertype_names()
            .iter()
            .any(|base| !reached.contains(base))
    }
}

impl Compare for TypeSupertypeRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "TYPE_SUPERTYPE_REMOVED",
        severity: Severity::Breaking,
        category: Category::Supertype,
        codes: &[Code::ParentRemoved],
        message: "{kind} {symbol} no longer has a supertype it had",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let pairs = change.public_pairs().into_iter();
        let found = pairs.filter(|pair| Self::drops_a_supertype(change, pair.old));
        change.report(found.map(|pair| pair.old).collect())
    }
}
