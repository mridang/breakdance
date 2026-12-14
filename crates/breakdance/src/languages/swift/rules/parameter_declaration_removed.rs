//! The parameter list rules: a position is removed, or a required position is added.

use super::prelude::*;

/// PARAMETER_DECLARATION_REMOVED catches a parameter position that the old callable had and the
/// new one lacks.
///
/// Old: `func move(to x: Int, by y: Int)`. New: `func move(to x: Int)`. Calls that pass `by` no
/// longer compile.
///
/// It breaks users because each call must match the parameter list, and a removed position makes
/// the call wrong. Exceptions: only callables present on both sides are compared, and a parameter
/// kept at its position under the same index is not reported even when its name changes.
pub struct ParameterDeclarationRemoved;

impl Compare for ParameterDeclarationRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_DECLARATION_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::ParameterRemoved],
        message: "public {symbol} parameter {name} was removed",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.callable_hits(|pair| {
            pair.removed_params().into_iter().map(move |param| {
                Hit::at(pair.new)
                    .parameter(param.name())
                    .with("name", param.name())
            })
        })
    }
}
