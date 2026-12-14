//! The PHP rule PROPERTY_VISIBILITY_NARROWED: A property becomes less visible.

use super::prelude::*;

/// A property becomes less visible: public to protected or private, or protected to private.
///
/// Example: `public $name` becomes `private $name`.
///
/// Breaks users who read or write the property from outside the class.
///
/// Exceptions: protected to private is not reported when the owning class is final.
pub struct PropertyVisibilityNarrowed;

impl Compare for PropertyVisibilityNarrowed {
    const SPEC: RuleSpec = RuleSpec {
        id: "PROPERTY_VISIBILITY_NARROWED",
        severity: Severity::Breaking,
        category: Category::Narrowed,
        codes: &[Code::AccessReduced],
        message: "property {symbol} visibility reduced: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).narrowed(SymbolKind::Property)
    }
}
