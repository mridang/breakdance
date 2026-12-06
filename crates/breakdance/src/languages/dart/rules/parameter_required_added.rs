//! The Dart rule that a shared callable gained a new required parameter.

use super::prelude::*;

/// A required parameter in the new callable that no old parameter has by name. Callers written
/// against the old signature do not pass it.
///
/// Example: `void send(String text)` becomes `void send(String text, {required int priority})`.
/// Callers stop compiling until they pass `priority`. An optional new parameter is not reported.
pub struct ParameterRequiredAdded;

impl Compare for ParameterRequiredAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_REQUIRED_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        message: "public {symbol} gained the required parameter {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        DartChange::of(change).hits(|pair| {
            pair.params_from_new()
                .into_iter()
                .filter(|(old, new)| old.is_none() && !new.is_optional())
                .map(|(_, new)| new.name().to_string())
                .collect::<Vec<_>>()
        })
    }
}
