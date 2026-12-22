//! The PHP rule PARAMETER_DECLARATION_REMOVED: A callable no longer declares a parameter it had.

use super::prelude::*;

/// A callable with fewer parameters than before, where a parameter that was there is gone from
/// the position it held and its place is taken by another parameter or the list ends early.
///
/// Example: `run($a, $b)` becomes `run($b)`, or `run($a, $b, $c)` becomes `run($a, $c)`.
///
/// Breaks callers that pass the parameter by position, whose arguments now land on the wrong
/// parameter.
///
/// A trailing parameter that was required is reported too: a subclass that overrides the method
/// with the old list now declares a required parameter the parent no longer has, which PHP
/// refuses to load, and a caller that passes it by name fails.
///
/// Exceptions: a removed trailing optional parameter is not reported. PHP ignores extra positional
/// arguments, so a caller that still passes it runs, and a subclass that loaded before still loads,
/// since its extra parameter was optional. Private callables are not compared, and neither are
/// removals that keep the names and the order of the parameters that remain.
pub struct ParameterDeclarationRemoved;

impl Compare for ParameterDeclarationRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_DECLARATION_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::ParameterRemoved],
        message: "parameter of {symbol} removed: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).callable_hits(|pair| {
            let (old, new) = (pair.old.params(), pair.new.params());
            let shrank = new.len() < old.len();
            let trailing = PhpChange::kept_in_place(old, new);
            let gone = old
                .iter()
                .filter(|o| new.iter().all(|n| n.name() != o.name()));
            match shrank {
                true => gone
                    .filter(|p| !trailing || !p.is_optional())
                    .map(|p| Graded::new(p.name()).parameter(p.name()))
                    .collect(),
                false => Vec::new(),
            }
        })
    }
}
