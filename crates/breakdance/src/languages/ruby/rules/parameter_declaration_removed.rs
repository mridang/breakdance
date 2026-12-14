//! The Ruby parameter removal rule: a callable that stops accepting a parameter it used to take.

use super::prelude::*;

/// Catches a method that no longer accepts a positional, keyword or catch-all parameter it used to
/// take.
///
/// Example: old `def run(a, b)`, new `def run(a)` reports `public Method Client#run lost parameter
/// b`.
///
/// It breaks users because a call that passes the removed parameter raises `ArgumentError`.
/// Exceptions: a removed positional parameter is fine when the new side takes a rest parameter, and
/// a removed keyword is fine when the new side takes `**opts`.
pub(crate) struct ParameterDeclarationRemoved;

impl Compare for ParameterDeclarationRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_DECLARATION_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::ParameterRemoved],
        message: "public {kind} {symbol} lost parameter {param}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        RubyChange::of(change).callable_hits(|pair| {
            let removed = pair.removed_params().into_iter();
            removed.map(move |name| RubyChange::hit(pair).with("param", name).parameter(name))
        })
    }
}
