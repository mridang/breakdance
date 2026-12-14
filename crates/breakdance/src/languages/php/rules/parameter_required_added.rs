//! The PHP rule PARAMETER_REQUIRED_ADDED: A callable gains a required parameter.

use super::facts::param::Required;
use super::prelude::*;

/// A callable gains a required parameter past the old parameter list.
///
/// Example: `run($a)` becomes `run($a, $b)`.
///
/// Breaks every caller that does not pass the new argument.
///
/// A variadic parameter that becomes a required one at its position is added too, since a caller
/// that passed no arguments for it now fails.
///
/// Exceptions: optional and variadic parameters are not required, so they are not reported.
pub struct ParameterRequiredAdded;

impl Compare for ParameterRequiredAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_REQUIRED_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::ParameterAdded],
        message: "required parameter added to {symbol}: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).callable_hits(|pair| {
            let (old, new) = (pair.old.params(), pair.new.params());
            (0..new.len())
                .filter(|&at| new.must_pass(at))
                .filter(|&at| at >= old.len() || old[at].is_variadic())
                .map(|at| Graded::new(new[at].name()).parameter(new[at].name()))
        })
    }
}
