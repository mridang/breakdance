//! The Dart rule that an optional parameter of a shared callable became required.

use super::prelude::*;

/// An optional parameter that keeps its position and name and becomes required. Callers that
/// omitted it stop compiling.
///
/// Example: `void log({String? tag})` becomes `void log({required String tag})`.
pub struct ParameterRequiredChanged;

impl Compare for ParameterRequiredChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_REQUIRED_CHANGED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ParameterMadeRequired],
        message: "public {symbol} made the parameter {detail} required",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        DartChange::of(change).param_facts(|pair, o, n| {
            let same = o.position() == n.position() && o.name() == n.name();
            (same && o.is_optional() && !n.is_optional())
                .then(|| Hit::about(pair.new, n.name().to_string()).parameter(n.name()))
        })
    }
}
