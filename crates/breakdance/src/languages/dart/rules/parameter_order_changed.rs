//! The Dart rule that a positional parameter of a shared callable moved to another position.

use super::prelude::*;

/// A positional parameter that keeps its name and moves to another position. Calls that pass it
/// by position now bind the wrong value.
///
/// Example: `void place(int x, int y)` becomes `void place(int y, int x)`.
pub struct ParameterOrderChanged;

impl Compare for ParameterOrderChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_ORDER_CHANGED",
        severity: Severity::Breaking,
        category: Category::Signature,
        codes: &[Code::ParameterMoved],
        message: "public {symbol} reordered the positional parameter {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        DartChange::of(change).param_facts(|pair, o, n| {
            let positional = o.is_positional() && n.is_positional();
            let moved = o.name() == n.name() && o.position() != n.position();
            (positional && moved).then(|| {
                Hit::about(pair.new, o.name().to_string())
                    .parameter(o.name())
                    .change(o.position().to_string(), n.position().to_string())
            })
        })
    }
}
