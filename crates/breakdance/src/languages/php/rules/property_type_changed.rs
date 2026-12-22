//! The PHP rule PROPERTY_TYPE_CHANGED: A property's native type changes.

use super::prelude::*;

/// A property's native type changes, shown with each type as a short label.
///
/// Example: `public int $n;` becomes `public string $n;`.
///
/// Breaks users who assign values of the old type, which now fail at runtime.
///
/// Exceptions: a property without a type on either side is not reported, since the page shows an
/// untyped property as `mixed` and cannot tell a removed type from a docblock that was dropped. The
/// page shows a docblock `@var` type like a native one, so a change of the documented type is
/// reported too.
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
            (!old.is_empty() && !new.is_empty() && !old.eq_ignore_ascii_case(new)).then(|| {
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
