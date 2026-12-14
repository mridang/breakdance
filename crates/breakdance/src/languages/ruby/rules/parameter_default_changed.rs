//! The Ruby default rule: an optional parameter whose default value changes, reported for review.

use super::prelude::*;

/// Catches an optional parameter whose default value changes. It is a review finding, not a
/// breaking one.
///
/// Example: old `def run(retries: 3)`, new `def run(retries: 5)` reports `parameter retries default
/// changed from 3 to 5`.
///
/// It is reported for review because omitted arguments now mean something else, but every existing
/// call still compiles and runs. Exceptions: required parameters, and defaults that are the same on
/// both sides, are not reported.
pub(crate) struct ParameterDefaultChanged;

impl Compare for ParameterDefaultChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_DEFAULT_CHANGED",
        severity: Severity::Review,
        category: Category::Value,
        codes: &[Code::DefaultChanged],
        message: "public {kind} {symbol} parameter {param} default changed from {from} to {to}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        RubyChange::of(change).callable_hits(|pair| {
            let optional = pair.same_named().into_iter().filter(|(o, n)| {
                o.is_optional() && n.is_optional() && o.default_text() != n.default_text()
            });
            optional.map(move |(o, n)| {
                let (from, to) = (o.default_text(), n.default_text());
                RubyChange::transition(pair, from.unwrap_or("none"), to.unwrap_or("none"))
                    .with("param", o.name())
                    .parameter(o.name())
                    .change(from.unwrap_or("(none)"), to.unwrap_or("(none)"))
            })
        })
    }
}
