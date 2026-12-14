//! The PHP rule CONSTANT_VISIBILITY_NARROWED: A constant becomes less visible.

use super::prelude::*;

/// A constant becomes less visible: public to protected or private, or protected to private.
///
/// Example: `public const LIMIT` becomes `protected const LIMIT`.
///
/// Breaks users who read the constant from outside the class.
///
/// Exceptions: protected to private is not reported when the owning class is final.
pub struct ConstantVisibilityNarrowed;

impl Compare for ConstantVisibilityNarrowed {
    const SPEC: RuleSpec = RuleSpec {
        id: "CONSTANT_VISIBILITY_NARROWED",
        severity: Severity::Breaking,
        category: Category::Narrowed,
        codes: &[Code::AccessReduced],
        message: "constant {symbol} visibility reduced: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).narrowed(SymbolKind::Constant)
    }
}
