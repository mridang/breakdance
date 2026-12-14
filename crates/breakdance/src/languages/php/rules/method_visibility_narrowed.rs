//! The PHP rule METHOD_VISIBILITY_NARROWED: A method becomes less visible.

use super::prelude::*;

/// A method becomes less visible: public to protected or private, or protected to private.
///
/// Example: `public function run()` becomes `protected function run()`.
///
/// Breaks users who call the method from outside the class.
///
/// Exceptions: protected to private is not reported when the owning class is final.
pub struct MethodVisibilityNarrowed;

impl Compare for MethodVisibilityNarrowed {
    const SPEC: RuleSpec = RuleSpec {
        id: "METHOD_VISIBILITY_NARROWED",
        severity: Severity::Breaking,
        category: Category::Narrowed,
        codes: &[Code::AccessReduced],
        message: "method {symbol} visibility reduced: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).narrowed(SymbolKind::Method)
    }
}
