//! The Dart rule that a shared field gained `final`.

use super::prelude::*;

/// A public field that gains `final`, so the code that assigns to it stops compiling.
///
/// Example: `int count = 0;` becomes `final int count = 0;`. Any `obj.count = 1` stops compiling.
pub struct FieldFinalAdded;

impl Compare for FieldFinalAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "FIELD_FINAL_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "public {symbol} became final",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        DartChange::of(change).gained(Some(SymbolKind::Field), "final", "final")
    }
}
