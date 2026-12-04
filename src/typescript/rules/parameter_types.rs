//! Parameter-type rule: the declared type text at a position changes, unless the change is a
//! widening.

use super::hit::{Hit, hit};
use super::macros::ts_rule;
use super::pairs::callable_pairs;
use super::side::Side;
use super::typing::assignable;

/// True when a parameter typed `old` accepts every value of type `new`, so the change is a
/// widening.
fn widens(old: Option<&str>, new: Option<&str>) -> bool {
    match (old, new) {
        (Some(a), Some(b)) => assignable(a, b),
        _ => false,
    }
}

/// The parameters whose declared type text differs at the same position, and is not a widening.
fn parameter_changed_type(old: &Side, new: &Side) -> Vec<Hit> {
    callable_pairs(old, new)
        .into_iter()
        .flat_map(|(o, n)| {
            o.params
                .iter()
                .flat_map(|p| {
                    n.params
                        .iter()
                        .filter(move |q| {
                            q.position == p.position
                                && q.ty != p.ty
                                && !widens(p.ty.as_deref(), q.ty.as_deref())
                        })
                        .map(|q| {
                            hit(
                                n,
                                format!(
                                    "{}: {} -> {}",
                                    p.name,
                                    p.ty.as_deref().unwrap_or(""),
                                    q.ty.as_deref().unwrap_or("")
                                ),
                            )
                        })
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

ts_rule!(
    /// PARAMETER_CHANGED_TYPE: a parameter's declared type text changed at the same position.
    ///
    /// Example: old `greet(name: string)`, new `greet(name: number)`.
    /// Why: arguments that were valid for the old type stop compiling.
    /// Exceptions: a widening, where the old type is assignable to the new one (for example
    /// `"a" | "b"` to `string`), breaks no caller and is not reported.
    ParameterChangedType,
    "PARAMETER_CHANGED_TYPE",
    "{symbol} parameter type changed: {detail}",
    parameter_changed_type
);
