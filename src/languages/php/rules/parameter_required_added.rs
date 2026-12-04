//! The PHP rule PARAMETER_REQUIRED_ADDED: A callable gains a required parameter.

use super::prelude::*;

/// A callable gains a required parameter past the old parameter list.
///
/// Example: `run($a)` becomes `run($a, $b)`.
///
/// Breaks every caller that does not pass the new argument.
///
/// Exceptions: optional and variadic parameters are not required, so they are not reported.
pub struct ParameterRequiredAdded;

impl Compare for ParameterRequiredAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_REQUIRED_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        message: "required parameter added to {symbol}: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).callable_hits(|pair| {
            let kept = pair.old.params().len();
            pair.new
                .params()
                .iter()
                .skip(kept)
                .filter(|p| p.is_required())
                .map(|p| p.name().to_string())
        })
    }
}
