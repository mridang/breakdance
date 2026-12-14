//! The PHP rule PROPERTY_INTERNAL_ADDED: A property is newly marked `@internal`.

use super::prelude::*;

/// A property is newly marked `@internal` in its documentation.
///
/// Example: a property whose PHPDoc gains `@internal`.
///
/// Breaks users because the property is no longer part of the public surface and may change without
/// notice.
///
/// Exceptions: a property that was already `@internal` is not reported again.
pub struct PropertyInternalAdded;

impl Compare for PropertyInternalAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "PROPERTY_INTERNAL_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::AccessReduced],
        message: "{symbol} became {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).became_internal(|pair| PhpChange::stays(pair, SymbolKind::Property))
    }
}
