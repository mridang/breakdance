//! The PHP rule PARAMETER_REQUIRED_CHANGED: A parameter with a default value becomes required.

use super::prelude::*;

/// A parameter that had a default value is required in the new callable.
///
/// Example: `run($a = 1)` becomes `run($a)`.
///
/// Breaks callers that relied on omitting the argument.
///
/// Exceptions: variadic parameters are not compared.
pub struct ParameterRequiredChanged;

impl Compare for ParameterRequiredChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_REQUIRED_CHANGED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        message: "parameter of {symbol} became required: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).callable_hits(|pair| {
            pair.old
                .params()
                .iter()
                .zip(pair.new.params())
                .filter(|(o, n)| o.is_optional() && !o.is_variadic() && n.is_required())
                .map(|(_, n)| n.name().to_string())
        })
    }
}
