//! RETURN_TYPE_CHANGED: a callable's declared return type text changed.

use super::prelude::*;

/// RETURN_TYPE_CHANGED: a callable's declared return type text changed.
///
/// Example: old `load(): string`, new `load(): number`.
/// Why: callers that use the result as the old type stop compiling.
/// Exceptions: a narrowing, where the new type is assignable to the old one (for example `"ok"`
/// for `string`, or `x is string` for `boolean`), breaks no caller, and a callable that declares no
/// return type on one side.
pub struct ReturnTypeChanged;

impl Compare for ReturnTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "RETURN_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::ReturnTypeChanged],
        message: "{symbol} return type changed: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.callable_hits(|pair| {
            pair.changed_return_texts()
                .map(|(old, new)| pair.new.hit(format!("{old} -> {new}")).change(old, new))
        })
    }
}
