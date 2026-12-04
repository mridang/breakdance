//! The TYPE_SUPERTYPE_REMOVED breakage rule, one of the Java rules over the IR.

use super::prelude::*;

/// Catches a public type that no longer reaches a direct supertype it had, neither directly nor
/// through a new supertype.
/// Example: `class Circle extends Shape` becomes `class Circle {}`.
/// It breaks users because code that assigns the type to the old supertype stops compiling.
/// Exceptions: a supertype still reached through a new supertype, and a type removed entirely.
pub struct TypeSupertypeRemoved;

impl Compare for TypeSupertypeRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "TYPE_SUPERTYPE_REMOVED",
        severity: Severity::Breaking,
        category: Category::Supertype,
        message: "{kind} {symbol} no longer has a supertype it had",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let pairs = change.public_pairs().into_iter();
        let found = pairs.filter(|pair| {
            let reached = change.new().ancestors(pair.old.qualified());
            let bases = pair.old.shape().supertype_names();
            bases.iter().any(|base| !reached.contains(base))
        });
        change.report(found.map(|pair| pair.old).collect())
    }
}
