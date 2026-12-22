//! The RETURN_TYPE_CHANGED breakage rule, one of the Java rules over the IR.

use super::facts::compat;
use super::prelude::*;

/// Catches a public or protected method of a public class whose result type changes.
/// Example: `public int size()` becomes `public long size()`.
/// It breaks users because callers that use the old result type stop compiling.
/// Exceptions: a result type that every caller can still use (any result where the method
/// returned nothing, a type the new side declares as a subtype, or the same type under renamed
/// type parameters), a result whose subtype relation the page cannot show, which
/// RETURN_TYPE_NARROWED leaves for review,, methods where either side has no recorded result type, and methods of a non-public
/// container.
pub struct ReturnTypeChanged;

impl Compare for ReturnTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "RETURN_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::ReturnTypeChanged],
        message: "{kind} {symbol} changed return type",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.changed_members(
            &[SymbolKind::Method],
            |pair| match (pair.old.returns(), pair.new.returns()) {
                (Some(a), Some(b)) => {
                    a != b
                        && !compat::return_compatible(change, pair, a, b)
                        && !compat::return_unproven(change, a, b)
                }
                _ => false,
            },
            |hit, pair| {
                hit.change(
                    pair.old.returns().unwrap_or("(none)"),
                    pair.new.returns().unwrap_or("(none)"),
                )
            },
        )
    }
}
