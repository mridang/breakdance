//! The Dart rule that the written default of an optional parameter of a shared callable changed.

use super::prelude::*;

/// An optional parameter that keeps its name and had a default value, and now has a different
/// default. Callers that relied on the old default get another value.
///
/// Example: `void retry({int attempts = 3})` becomes `void retry({int attempts = 5})`.
pub struct ParameterDefaultChanged;

impl Compare for ParameterDefaultChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_DEFAULT_CHANGED",
        severity: Severity::Breaking,
        category: Category::Value,
        codes: &[Code::DefaultChanged],
        message: "public {symbol} changed the default of parameter {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        DartChange::of(change).param_facts(|pair, o, n| {
            match (o.default_value(), n.default_value()) {
                (Some(before), Some(after)) if o.name() == n.name() && before != after => Some(
                    Hit::about(pair.new, n.name().to_string())
                        .parameter(n.name())
                        .change(before, after),
                ),
                _ => None,
            }
        })
    }
}
