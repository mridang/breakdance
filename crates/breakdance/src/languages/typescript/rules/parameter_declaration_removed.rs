//! PARAMETER_DECLARATION_REMOVED: a parameter position the old signature had is gone.

use super::prelude::*;

/// PARAMETER_DECLARATION_REMOVED: a parameter position the old signature had is gone.
///
/// Example: old `greet(name: string, loud: boolean)`, new `greet(name: string)`.
/// Why: a call that passes the dropped argument stops compiling.
/// Exceptions: a position that is still present under the same index, even if renamed.
pub struct ParameterDeclarationRemoved;

impl Compare for ParameterDeclarationRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_DECLARATION_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::ParameterRemoved],
        message: "{symbol} parameter {detail} was removed",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.callable_hits(|pair| {
            let removed = pair.removed_params().into_iter();
            removed.map(move |param| pair.new.hit(param.name()).parameter(param.name()))
        })
    }
}
