//! The Ruby required rule: an optional parameter that becomes required.

use super::prelude::*;

/// Catches an optional parameter that becomes required.
///
/// Example: old `def run(a = 1)`, new `def run(a)` reports `public Method Client#run parameter a
/// became required`.
///
/// It breaks users because calls that omit the parameter raise `ArgumentError`. Exceptions: a
/// parameter that is required on both sides, a new optional parameter, and a callable that also gained a required parameter (reported as that addition), are not reported.
pub(crate) struct ParameterRequiredChanged;

impl Compare for ParameterRequiredChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_REQUIRED_CHANGED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ParameterMadeRequired],
        message: "public {kind} {symbol} parameter {param} became required",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        RubyChange::of(change).callable_hits(|pair| {
            // A callable that also gained a required parameter breaks every old call already.
            let covered = !pair.added_required().is_empty();
            let pairs = pair.same_named().into_iter();
            let required =
                pairs.filter(move |(o, n)| !covered && o.is_optional() && !n.is_optional());
            required.map(move |(o, _)| {
                RubyChange::hit(pair)
                    .with("param", o.name())
                    .parameter(o.name())
            })
        })
    }
}
