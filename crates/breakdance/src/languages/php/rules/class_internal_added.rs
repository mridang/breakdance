//! The PHP rule CLASS_INTERNAL_ADDED: A class, interface or trait is newly marked `@internal`.

use super::prelude::*;

/// A class, interface or trait is newly marked `@internal` in its documentation.
///
/// Example: a class whose PHPDoc gains `@internal`.
///
/// Breaks users because the symbol is no longer part of the public surface and may change without
/// notice.
///
/// Exceptions: a symbol that was already `@internal` is not reported again.
pub struct ClassInternalAdded;

impl Compare for ClassInternalAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "CLASS_INTERNAL_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::AccessReduced],
        message: "{symbol} became {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).became_internal(|pair| PhpChange::is_any(pair.old, &CLASS_LIKE))
    }
}
