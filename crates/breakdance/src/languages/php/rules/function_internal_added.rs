//! The PHP rule FUNCTION_INTERNAL_ADDED: A function is newly marked `@internal`.

use super::prelude::*;

/// A function is newly marked `@internal` in its documentation.
///
/// Example: a function whose PHPDoc gains `@internal`.
///
/// Breaks users because the function is no longer part of the public surface and may change without
/// notice.
///
/// Exceptions: a function that was already `@internal` is not reported again.
pub struct FunctionInternalAdded;

impl Compare for FunctionInternalAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "FUNCTION_INTERNAL_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::AccessReduced],
        message: "{symbol} became {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).became_internal(|pair| PhpChange::stays(pair, SymbolKind::Function))
    }
}
