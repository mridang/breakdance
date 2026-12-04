//! Parameter-list rules: a position removed, a new required position, or an optional one made
//! required.

use super::hit::{Hit, hit};
use super::macros::ts_rule;
use super::pairs::callable_pairs;
use super::side::Side;

/// The positions the old callable had that the new one no longer has.
fn parameter_removed(old: &Side, new: &Side) -> Vec<Hit> {
    callable_pairs(old, new)
        .into_iter()
        .flat_map(|(o, n)| {
            o.params
                .iter()
                .filter(|p| !n.params.iter().any(|q| q.position == p.position))
                .map(|p| hit(n, p.name.clone()))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The new required, non-rest positions that the old callable did not have.
fn parameter_added_required(old: &Side, new: &Side) -> Vec<Hit> {
    callable_pairs(old, new)
        .into_iter()
        .flat_map(|(o, n)| {
            n.params
                .iter()
                .filter(|q| !q.optional && !q.variadic)
                .filter(|q| !o.params.iter().any(|p| p.position == q.position))
                .map(|q| hit(n, q.name.clone()))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The positions that were optional on the old side and are required on the new one.
fn parameter_changed_required(old: &Side, new: &Side) -> Vec<Hit> {
    callable_pairs(old, new)
        .into_iter()
        .flat_map(|(o, n)| {
            o.params
                .iter()
                .filter(|p| p.optional)
                .flat_map(|p| {
                    n.params
                        .iter()
                        .filter(move |q| q.position == p.position && !q.optional)
                        .map(|q| hit(n, q.name.clone()))
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

ts_rule!(
    /// PARAMETER_REMOVED: a parameter position the old signature had is gone.
    ///
    /// Example: old `greet(name: string, loud: boolean)`, new `greet(name: string)`.
    /// Why: a call that passes the dropped argument stops compiling.
    /// Exceptions: a position that is still present under the same index, even if renamed.
    ParameterRemoved,
    "PARAMETER_REMOVED",
    "{symbol} parameter {detail} was removed",
    parameter_removed
);

ts_rule!(
    /// PARAMETER_ADDED_REQUIRED: a new required parameter at a position the old one did not have.
    ///
    /// Example: old `greet(name: string)`, new `greet(name: string, loud: boolean)`.
    /// Why: every existing call that omits the new argument stops compiling.
    /// Exceptions: optional parameters, rest parameters, and positions the old signature had.
    ParameterAddedRequired,
    "PARAMETER_ADDED_REQUIRED",
    "{symbol} gained required parameter {detail}",
    parameter_added_required
);

ts_rule!(
    /// PARAMETER_CHANGED_REQUIRED: an optional parameter at a position became required.
    ///
    /// Example: old `greet(name: string, loud?: boolean)`, new `greet(name: string, loud:
    /// boolean)`.
    /// Why: calls that omit the argument stop compiling.
    /// Exceptions: a parameter that stays optional, and one that was already required.
    ParameterChangedRequired,
    "PARAMETER_CHANGED_REQUIRED",
    "{symbol} parameter {detail} became required",
    parameter_changed_required
);
