//! The CONSTANT_VALUE_REMOVED breakage rule, one of the Java rules over the IR.

use super::prelude::*;

/// Catches a public or protected constant of a public class that is no longer a compile-time
/// constant on the new side: it loses `static` or `final`, or its initializer stops being a
/// constant expression.
/// Example: `public static final int MAX = 3;` becomes `public static int MAX = 3;`.
/// It breaks users because a constant can be used where only a constant expression is allowed,
/// such as a `case` label or an annotation value, and those uses stop compiling.
/// Exceptions: constants that keep their value, and instance fields. An instance field with a
/// literal initializer is not a constant, so removing its `final` changes nothing for callers.
pub struct ConstantValueRemoved;

impl Compare for ConstantValueRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "CONSTANT_VALUE_REMOVED",
        severity: Severity::Breaking,
        category: Category::Value,
        codes: &[Code::ValueRemoved],
        message: "{kind} {symbol} is no longer a compile-time constant",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.lost_constants(|hit, pair| hit.before(pair.old.value_text().unwrap_or("(none)")))
    }
}
