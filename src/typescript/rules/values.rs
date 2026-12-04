//! Value rule: a constant or variable with a value gets another value.

use super::group::Group;
use super::hit::{Hit, hit};
use super::macros::ts_rule;
use super::pairs::grouped;
use super::side::Side;

/// The constants and variables whose value text differs on both sides.
fn constant_value_changed(old: &Side, new: &Side) -> Vec<Hit> {
    grouped(old, new)
        .into_iter()
        .filter(|(_, _, go, gn)| *go == Group::Value && *gn == Group::Value)
        .filter_map(|(o, n, _, _)| match (&o.row.value, &n.row.value) {
            (Some(a), Some(b)) if a != b => Some(hit(n, format!("{a} -> {b}"))),
            _ => None,
        })
        .collect()
}

ts_rule!(
    /// CONSTANT_VALUE_CHANGED: a constant or variable with a value has another value.
    ///
    /// Example: old `export const RETRIES = 3;`, new `export const RETRIES = 5;`.
    /// Why: code that depends on the old value, such as a literal type or a switch, changes
    /// behaviour.
    /// Exceptions: a value that is not recorded on one side, and values of other groups.
    ConstantValueChanged,
    "CONSTANT_VALUE_CHANGED",
    "{symbol} value changed: {detail}",
    constant_value_changed
);
