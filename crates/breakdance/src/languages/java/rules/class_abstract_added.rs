//! The CLASS_ABSTRACT_ADDED breakage rule, one of the Java rules over the IR.

use super::prelude::*;

/// Catches a public class that gains the abstract modifier.
/// Example: `public class Shape {}` becomes `public abstract class Shape {}`.
/// It breaks users because every `new Shape()` in their code stops compiling.
/// Exceptions: a class that was already abstract, and interfaces and enums, which are not classes
/// here.
pub struct ClassAbstractAdded;

impl Compare for ClassAbstractAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "CLASS_ABSTRACT_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "public {kind} {symbol} became abstract",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.changed_types(
            SymbolKind::Class,
            |pair| pair.gained_modifier("abstract"),
            |hit, _| hit.modifier("abstract"),
        )
    }
}
