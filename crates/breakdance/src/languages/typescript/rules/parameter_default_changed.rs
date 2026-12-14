//! PARAMETER_DEFAULT_CHANGED: a parameter's default value changed.

use super::prelude::*;

/// PARAMETER_DEFAULT_CHANGED: a parameter's default value changed.
///
/// Example: old `greet(name = "world")`, new `greet(name = "there")`.
/// Why: callers that relied on the old default now get different behaviour without a compile
/// error.
/// Exceptions: a parameter that gains or loses its default is not compared here.
pub struct ParameterDefaultChanged;

impl Compare for ParameterDefaultChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_DEFAULT_CHANGED",
        severity: Severity::Breaking,
        category: Category::Value,
        codes: &[Code::DefaultChanged],
        message: "{symbol} parameter default changed: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.callable_hits(|pair| {
            let params = pair.same_position_params().into_iter();
            params.filter_map(move |(old, new)| {
                let (from, to) = (old.default_text()?, new.default_text()?);
                (from != to).then(|| {
                    pair.new
                        .hit(format!("{}: {from} -> {to}", old.name()))
                        .parameter(old.name())
                        .change(from, to)
                })
            })
        })
    }
}
