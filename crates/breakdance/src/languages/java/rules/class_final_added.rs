//! The CLASS_FINAL_ADDED breakage rule, one of the Java rules over the IR.

use super::prelude::*;

/// Catches a public class that gains the final modifier.
/// Example: `public class Base {}` becomes `public final class Base {}`.
/// It breaks users because every subclass of the class stops compiling.
/// Exceptions: a class that was already final.
pub struct ClassFinalAdded;

impl Compare for ClassFinalAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "CLASS_FINAL_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "public {kind} {symbol} became final",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.changed_types(
            SymbolKind::Class,
            |pair| pair.gained_modifier("final"),
            |hit, _| hit.modifier("final"),
        )
    }
}
