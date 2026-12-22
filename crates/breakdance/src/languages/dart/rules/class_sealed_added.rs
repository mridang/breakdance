//! The Dart rule that a shared class became sealed.

use super::prelude::*;

/// A shared class that gains `sealed`, so code outside its library can no longer construct, extend
/// or implement it.
///
/// Example: `class Shape {}` becomes `sealed class Shape {}`. A `class Circle extends Shape` in
/// another package stops compiling, and so does `Shape()`.
///
/// It has a rule of its own so that this row is always there, whatever else is reported about the
/// class: the removal of the class's generative constructors relies on it (see
/// `DartChange::sealed_away`).
pub struct ClassSealedAdded;

impl Compare for ClassSealedAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "CLASS_SEALED_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "public {symbol} became sealed",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        DartChange::of(change).gained(Some(SymbolKind::Class), "sealed", "sealed")
    }
}
