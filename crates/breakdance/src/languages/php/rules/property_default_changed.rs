//! The PHP rule PROPERTY_DEFAULT_CHANGED: A property's default value changes.

use super::prelude::*;

/// A property's default value changes. A missing default reads as `null`, so no default and `null`
/// are the same.
///
/// Example: `public $mode = 'a';` becomes `public $mode = 'b';`.
///
/// Breaks users whose code depends on the initial value of the property.
///
/// Exceptions: no default and an explicit `null` default are not a change.
pub struct PropertyDefaultChanged;

impl Compare for PropertyDefaultChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PROPERTY_DEFAULT_CHANGED",
        severity: Severity::Breaking,
        category: Category::Value,
        codes: &[Code::DefaultChanged],
        message: "property {symbol} default changed: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).attribute_hits(SymbolKind::Property, |_, (_, old), (_, new)| {
            (!PhpChange::same_default(old, new)).then(|| {
                let (before, after) = (PhpChange::default_text(old), PhpChange::default_text(new));
                Graded::new(format!("{before} -> {after}")).change(before, after)
            })
        })
    }
}
