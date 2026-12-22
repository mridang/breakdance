//! The Dart rule that a parameter of a shared public callable is gone.

use super::prelude::*;

/// A parameter the old callable had that the new one lost. A parameter is still present when the
/// new signature has one with its name or at its position.
///
/// Example: `void open({bool animate})` becomes `void open()`. Callers that pass `animate` stop
/// compiling.
pub struct ParameterDeclarationRemoved;

impl Compare for ParameterDeclarationRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_DECLARATION_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::ParameterRemoved],
        message: "public {symbol} no longer has the parameter {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        DartChange::of(change).facts_of(|pair| {
            let renamed = pair.renamed_keywords();
            pair.old
                .params()
                .iter()
                .filter(|p| {
                    pair.new.param_named(p.name()).is_none()
                        && if p.is_named() {
                            renamed.iter().all(|(old, _)| old.name() != p.name())
                        } else {
                            pair.new.parameter_at(p.position()).is_none()
                        }
                })
                .map(|p| Hit::about(pair.new, p.name().to_string()).parameter(p.name()))
                .collect::<Vec<_>>()
        })
    }
}
