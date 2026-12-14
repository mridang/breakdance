//! The Ruby parameter type rule: a parameter whose declared type text changes.

use super::prelude::*;

/// Catches a parameter whose declared type text changes between the two sides.
///
/// Example: RBS `(String name)` becoming `(Integer name)` reports `parameter name changed type from
/// String to Integer`.
///
/// It breaks users because a caller that passes the old type no longer matches the signature.
/// Exceptions: positional parameters are compared by position only when the count is the same,
/// keywords by name, and an unchanged text is not reported.
pub(crate) struct ParameterTypeChanged;

impl Compare for ParameterTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::ParameterTypeChanged, Code::ParameterPassingChanged],
        message: "public {kind} {symbol} parameter {param} changed type from {from} to {to}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        RubyChange::of(change).callable_hits(|pair| {
            let changed = pair.retyped().into_iter();
            changed.map(move |(name, from, to)| {
                RubyChange::transition(pair, from, to)
                    .code(Code::ParameterTypeChanged)
                    .with("param", name)
                    .parameter(name)
            })
        })
    }
}
