//! The PHP rule PROPERTY_READONLY_ADDED: A property gains the `readonly` modifier.

use super::prelude::*;

/// A property gains the `readonly` modifier.
///
/// Example: `public int $id;` becomes `public readonly int $id;`.
///
/// Breaks users who assign the property after construction, since the assignment now fails.
///
/// Exceptions: none.
pub struct PropertyReadonlyAdded;

impl Compare for PropertyReadonlyAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "PROPERTY_READONLY_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "property {symbol} became {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).gained(SymbolKind::Property, Modifier::Readonly)
    }
}
