//! The PHP rule METHOD_SCOPE_CHANGED: A method switches between static and instance.

use super::prelude::*;

/// A method switches between static and instance.
///
/// Example: `public function make()` becomes `public static function make()`.
///
/// Breaks users who call it as `$obj->make()` or as `Cls::make()`, whichever form stopped working.
///
/// Exceptions: none.
pub struct MethodScopeChanged;

impl Compare for MethodScopeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "METHOD_SCOPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded, Code::ModifierRemoved],
        message: "method {symbol} changed scope: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).scope_changed(SymbolKind::Method)
    }
}
