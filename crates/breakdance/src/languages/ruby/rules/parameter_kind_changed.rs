//! The Ruby parameter kind rule: a parameter whose kind changes, such as positional to keyword.

use super::facts::params::passing_word;
use super::prelude::*;

/// Catches a parameter whose kind changes, such as positional to keyword.
///
/// Example: old `def run(retries)`, new `def run(retries:)` reports `public Method Client#run
/// parameter retries changed from positional to keyword`.
///
/// It breaks users because positional calls no longer bind the parameter by position. Exceptions:
/// parameters of the same kind are not reported, and a parameter is matched by name.
pub(crate) struct ParameterKindChanged;

impl Compare for ParameterKindChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_KIND_CHANGED",
        severity: Severity::Breaking,
        category: Category::Signature,
        codes: &[Code::ParameterPassingChanged],
        message: "public {kind} {symbol} parameter {param} changed from {from} to {to}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        RubyChange::of(change).callable_hits(|pair| {
            let pairs = pair.same_named().into_iter();
            let swapped = pair.swapped_catch_alls().into_iter();
            pairs.chain(swapped).filter_map(move |(o, n)| {
                let (from, to) = (o.passing()?, n.passing()?);
                (passing_word(from) != passing_word(to)).then(|| {
                    RubyChange::transition(pair, passing_word(from), passing_word(to))
                        .with("param", o.name())
                        .parameter(o.name())
                })
            })
        })
    }
}
