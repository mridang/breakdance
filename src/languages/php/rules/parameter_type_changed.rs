//! The PHP rule PARAMETER_TYPE_CHANGED: A parameter's type changes by more than adding `null`.

use super::prelude::*;

/// A parameter's type changes to something other than the old type or the old type with `null`
/// added.
///
/// Example: `run(int $a)` becomes `run(string $a)`.
///
/// Breaks callers that pass values of the old type, which now fail at runtime.
///
/// Exceptions: adding `|null` widens the type and is not reported; no type or `mixed` accepts every
/// value.
pub struct ParameterTypeChanged;

impl Compare for ParameterTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        message: "parameter of {symbol} changed type: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).callable_hits(|pair| {
            pair.old
                .params()
                .iter()
                .zip(pair.new.params())
                .map(|(o, n)| (o, o.written_type(), n.written_type()))
                .filter(|(_, _, new)| !new.is_empty() && *new != "mixed")
                .filter(|(_, old, new)| old != new && *new != format!("{old}|null"))
                .map(|(o, old, new)| format!("{}: {} -> {new}", o.name(), PhpChange::label(old)))
        })
    }
}
