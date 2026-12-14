//! The PHP rule PARAMETER_REQUIRED_CHANGED: A parameter with a default value becomes required.

use super::facts::param::Required;
use super::prelude::*;

/// A parameter that had a default value is required in the new callable.
///
/// Example: `run($a = 1)` becomes `run($a)`.
///
/// Breaks callers that relied on omitting the argument.
///
/// Exceptions: variadic parameters are not compared. A parameter with a default that a required
/// parameter follows is required already, since PHP ignores the default, so it is not reported.
pub struct ParameterRequiredChanged;

impl Compare for ParameterRequiredChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_REQUIRED_CHANGED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ParameterMadeRequired],
        message: "parameter of {symbol} became required: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).callable_hits(|pair| {
            let (old, new) = (pair.old.params(), pair.new.params());
            (0..old.len().min(new.len()))
                .filter(|&at| !old[at].is_variadic() && !old.must_pass(at))
                .filter(|&at| new.must_pass(at))
                .map(|at| Graded::new(new[at].name()).parameter(new[at].name()))
        })
    }
}
