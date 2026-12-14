//! The PHP rule RETURN_REFERENCE_CHANGED: A callable starts or stops returning by reference.

use super::prelude::*;

/// A callable switches between returning by reference and returning by value.
///
/// Example: `function &items()` becomes `function items()`.
///
/// Breaks callers that rely on writing through the returned reference.
///
/// Exceptions: private callables are not compared.
pub struct ReturnReferenceChanged;

impl Compare for ReturnReferenceChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "RETURN_REFERENCE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ReturnPassingChanged],
        message: "return of {symbol} changed by-reference: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let by_ref =
            |symbol: &Symbol| symbol.shape().attribute("ext.returns_by_ref") == Some("true");
        PhpChange::of(change).callable_hits(|pair| match (by_ref(pair.old), by_ref(pair.new)) {
            (true, false) => {
                Some(Graded::new("by-reference -> by-value").change("by-reference", "by-value"))
            }
            (false, true) => {
                Some(Graded::new("by-value -> by-reference").change("by-value", "by-reference"))
            }
            _ => None,
        })
    }
}
