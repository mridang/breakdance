//! The PHP rule PARAMETER_DEFAULT_CHANGED: An optional parameter's default value changes.

use super::facts::param::Required;
use super::prelude::*;

/// An optional parameter keeps its place and gets a different default value.
///
/// Example: `run($a = 1)` becomes `run($a = 2)`.
///
/// Breaks callers that leave the argument out and relied on the old value.
///
/// Exceptions: a parameter that gains or loses its default is not reported here (losing it is
/// PARAMETER_REQUIRED_CHANGED). A default that a required parameter follows is ignored by PHP, so
/// it is not compared, and neither are variadic parameters.
pub struct ParameterDefaultChanged;

impl Compare for ParameterDefaultChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_DEFAULT_CHANGED",
        severity: Severity::Breaking,
        category: Category::Value,
        codes: &[Code::DefaultChanged],
        message: "default value of {symbol} changed: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).callable_hits(|pair| {
            let (old, new) = (pair.old.params(), pair.new.params());
            (0..old.len().min(new.len()))
                .filter(|&at| !old[at].is_variadic() && !new[at].is_variadic())
                .filter(|&at| !old.must_pass(at) && !new.must_pass(at))
                .filter(|&at| old[at].default_differs_from(&new[at]))
                .map(|at| {
                    let from = old[at].default_text().unwrap_or("");
                    let to = new[at].default_text().unwrap_or("");
                    Graded::new(format!("{}: {from} -> {to}", new[at].name()))
                        .parameter(new[at].name())
                        .change(from, to)
                })
        })
    }
}
