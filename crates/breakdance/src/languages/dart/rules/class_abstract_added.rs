//! The Dart rule that a shared class became abstract.

use super::prelude::*;

/// A shared class that becomes abstract, so `ClassName()` stops compiling for code that constructs
/// it.
///
/// Example: `class Cache {}` becomes `abstract class Cache {}`. `Cache()` no longer compiles.
pub struct ClassAbstractAdded;

impl Compare for ClassAbstractAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "CLASS_ABSTRACT_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "public {symbol} became abstract",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        DartChange::of(change).gained(Some(SymbolKind::Class), "abstract", "abstract")
    }
}
