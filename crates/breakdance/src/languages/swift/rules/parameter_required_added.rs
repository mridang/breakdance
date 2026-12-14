//! The parameter list rules: a position is removed, or a required position is added.

use super::prelude::*;

/// PARAMETER_REQUIRED_ADDED catches a new parameter position with no default that the old callable
/// lacked.
///
/// Old: `func fetch(id: Int)`. New: `func fetch(id: Int, cache: Bool)`. Every existing call to
/// `fetch` fails to compile.
///
/// It breaks users because existing calls do not pass the new argument. Exceptions: a defaulted
/// parameter and a variadic one are optional for callers, so they are not reported.
pub struct ParameterRequiredAdded;

impl Compare for ParameterRequiredAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_REQUIRED_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::ParameterAdded],
        message: "public {symbol} gained required parameter {name}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.callable_hits(|pair| {
            pair.added_params()
                .into_iter()
                .filter(|param| !param.is_optional() && !param.is_variadic())
                .map(move |param| {
                    Hit::at(pair.new)
                        .parameter(param.name())
                        .with("name", param.name())
                })
        })
    }
}
