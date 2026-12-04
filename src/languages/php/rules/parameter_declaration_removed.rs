//! The PHP rule PARAMETER_DECLARATION_REMOVED: A callable no longer declares a parameter it had.

use super::prelude::*;

/// A callable no longer declares a parameter the old one had, matched by position past the new
/// list.
///
/// Example: `run($a, $b)` becomes `run($a)`.
///
/// Breaks users who pass the removed argument, which now fails or is ignored.
///
/// Exceptions: private callables are not compared.
pub struct ParameterDeclarationRemoved;

impl Compare for ParameterDeclarationRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_DECLARATION_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        message: "parameter of {symbol} removed: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).callable_hits(|pair| {
            let kept = pair.new.params().len();
            pair.old
                .params()
                .iter()
                .skip(kept)
                .map(|p| p.name().to_string())
        })
    }
}
