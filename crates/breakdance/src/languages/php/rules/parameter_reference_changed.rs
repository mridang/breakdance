//! The PHP rule PARAMETER_REFERENCE_CHANGED: A parameter changes between by-value and by-reference.

use super::prelude::*;

/// A parameter switches between by-value and by-reference, matched by position.
///
/// Example: `run(array $a)` becomes `run(array &$a)`.
///
/// Breaks callers that pass a value the callee now modifies in place, or that rely on the callee
/// not writing to it.
///
/// Exceptions: private callables are not compared.
pub struct ParameterReferenceChanged;

impl Compare for ParameterReferenceChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_REFERENCE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ParameterPassingChanged],
        message: "parameter of {symbol} changed by-reference: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).callable_hits(|pair| {
            pair.old
                .params()
                .iter()
                .zip(pair.new.params())
                .filter_map(|(o, n)| match (o.is_by_ref(), n.is_by_ref()) {
                    (true, false) => Some(format!("{}: by-reference -> by-value", o.name())),
                    (false, true) => Some(format!("{}: by-value -> by-reference", o.name())),
                    _ => None,
                })
        })
    }
}
