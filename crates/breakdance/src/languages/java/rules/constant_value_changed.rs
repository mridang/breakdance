//! The CONSTANT_VALUE_CHANGED breakage rule, one of the Java rules over the IR.

use super::prelude::*;

/// Catches a public or protected constant of a public class whose value differs on the new side.
/// Example: `public static final int MAX = 3;` becomes `... = 4;`.
/// It breaks users because compiled callers inline the old value and keep it until they are
/// rebuilt.
/// Exceptions: constants with the same value, and constants of a non-public container.
pub struct ConstantValueChanged;

impl Compare for ConstantValueChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "CONSTANT_VALUE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Value,
        codes: &[Code::ValueChanged],
        message: "{kind} {symbol} changed constant value",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.changed_members(
            &[SymbolKind::Constant],
            |pair| {
                matches!((pair.old.value_text(), pair.new.value_text()), (Some(a), Some(b)) if a != b)
            },
            |hit, pair| {
                hit.change(
                    pair.old.value_text().unwrap_or("(none)"),
                    pair.new.value_text().unwrap_or("(none)"),
                )
            },
        )
    }
}
