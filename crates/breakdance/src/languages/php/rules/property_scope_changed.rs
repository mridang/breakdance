//! The PHP rule PROPERTY_SCOPE_CHANGED: A property switches between static and instance.

use super::prelude::*;

/// A property switches between static and instance.
///
/// Example: `public $cache;` becomes `public static $cache;`.
///
/// Breaks users who access it through `$this->` or `self::` with the other form.
///
/// Exceptions: none.
pub struct PropertyScopeChanged;

impl Compare for PropertyScopeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PROPERTY_SCOPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded, Code::ModifierRemoved],
        message: "property {symbol} changed scope: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).scope_changed(SymbolKind::Property)
    }
}
