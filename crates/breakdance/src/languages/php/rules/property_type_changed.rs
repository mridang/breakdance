//! The PHP rule PROPERTY_TYPE_CHANGED: A property's native type changes.

use super::prelude::*;

/// A property's native type changes, shown with each type as a short label.
///
/// Example: `public int $n;` becomes `public string $n;`.
///
/// Breaks users who assign values of the old type, which now fail at runtime.
///
/// Exceptions: none.
pub struct PropertyTypeChanged;

impl Compare for PropertyTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PROPERTY_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::TypeChanged],
        message: "property {symbol} type changed: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).attribute_hits(SymbolKind::Property, |_, (old, _), (new, _)| {
            (!old.eq_ignore_ascii_case(new)).then(|| {
                Graded::new(format!(
                    "{} -> {}",
                    PhpChange::label(old),
                    PhpChange::label(new)
                ))
                .change(PhpChange::absent(old), PhpChange::absent(new))
            })
        })
    }
}
