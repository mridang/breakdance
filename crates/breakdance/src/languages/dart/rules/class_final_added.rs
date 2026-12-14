//! The Dart rule that a shared class became final.

use super::prelude::*;

/// A shared class that gains `final`, so code outside its library can no longer extend or
/// implement it.
///
/// Example: `class Shape {}` becomes `final class Shape {}`. A `class Circle extends Shape` in
/// another package stops compiling.
pub struct ClassFinalAdded;

impl Compare for ClassFinalAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "CLASS_FINAL_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "public {symbol} became final",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        DartChange::of(change).gained(Some(SymbolKind::Class), "final", "final")
    }
}
