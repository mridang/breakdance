//! Return-type rule: the declared return type text changes, unless the new type is narrower.

use super::hit::{Hit, hit};
use super::macros::ts_rule;
use super::pairs::callable_pairs;
use super::side::Side;
use super::typing::assignable;

/// The callables whose declared return text differs, when both sides declare one and the new type
/// is not assignable to the old one.
fn return_changed_type(old: &Side, new: &Side) -> Vec<Hit> {
    callable_pairs(old, new)
        .into_iter()
        .filter_map(|(o, n)| match (&o.returns, &n.returns) {
            (Some(a), Some(b)) if a != b && !assignable(b, a) => {
                Some(hit(n, format!("{a} -> {b}")))
            }
            _ => None,
        })
        .collect()
}

ts_rule!(
    /// RETURN_CHANGED_TYPE: a callable's declared return type text changed.
    ///
    /// Example: old `load(): string`, new `load(): number`.
    /// Why: callers that use the result as the old type stop compiling.
    /// Exceptions: a narrowing, where the new type is assignable to the old one (for example
    /// `"ok"` for `string`), breaks no caller, and a callable that declares no return type on one
    /// side.
    ReturnChangedType,
    "RETURN_CHANGED_TYPE",
    "{symbol} return type changed: {detail}",
    return_changed_type
);
