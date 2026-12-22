//! The Ruby required-parameter rule: a callable that gains a required positional or keyword
//! parameter.

use super::prelude::*;

/// Catches a method that gains a required positional or keyword parameter.
///
/// Example: old `def run(a)`, new `def run(a, b)` reports `public Method Client#run gained required
/// parameter b`.
///
/// It breaks users because every existing call that omits the new parameter raises `ArgumentError`.
/// Exceptions: optional parameters are not reported, and neither is a keyword the old signature
/// already had, because one that lost its default is reported once by PARAMETER_REQUIRED_CHANGED.
pub(crate) struct ParameterRequiredAdded;

impl Compare for ParameterRequiredAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_REQUIRED_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::ParameterAdded],
        message: "public {kind} {symbol} gained required parameter {param}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        RubyChange::of(change).callable_hits(|pair| {
            let added = pair.added_required().into_iter();
            added.map(move |name| RubyChange::hit(pair).with("param", name).parameter(name))
        })
    }
}
