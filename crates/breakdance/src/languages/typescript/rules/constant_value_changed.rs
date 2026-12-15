//! CONSTANT_VALUE_CHANGED: a constant or variable with a value gets another value.

use super::prelude::*;

/// CONSTANT_VALUE_CHANGED: a constant or variable with a value has another value.
///
/// Example: old `export const RETRIES = 3;`, new `export const RETRIES = 5;`.
/// Why: code that depends on the old value, such as a literal type or a switch, changes behaviour.
/// Exceptions: a value that is not recorded on one side, and values of other groups.
pub struct ConstantValueChanged;

/// What TypeDoc prints for a value it will not write out, such as `Symbol('Name')`.
const UNPRINTED: &str = "...";

/// The value as a reader should see it: TypeDoc's `...` stands for a computed value, and a
/// sentence that says it changed from three dots tells the reader nothing.
pub(crate) fn readable(value: &str) -> &str {
    match value == UNPRINTED {
        true => "a computed value",
        false => value,
    }
}

impl Compare for ConstantValueChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "CONSTANT_VALUE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Value,
        codes: &[Code::ValueChanged],
        message: "{symbol} value changed: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.grouped_hits(|pair| {
            pair.changed_texts(Symbol::value_text)
                .filter(|_| pair.both_are(Group::Value))
                .map(|(old, new)| {
                    let (old, new) = (readable(old), readable(new));
                    pair.new.hit(format!("{old} -> {new}")).change(old, new)
                })
        })
    }
}

#[cfg(test)]
#[path = "constant_value_changed.test.rs"]
mod tests;
