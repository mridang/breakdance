//! CONSTANT_VALUE_CHANGED: a constant or variable with a value gets another value.

use super::prelude::*;

/// CONSTANT_VALUE_CHANGED: a constant or variable with a value has another value.
///
/// Example: old `export const RETRIES = 3;`, new `export const RETRIES = 5;`.
/// Why: code that depends on the old value, such as a literal type or a switch, changes behaviour.
/// Exceptions: a value that is not recorded on one side, and values of other groups.
pub struct ConstantValueChanged;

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
                .map(|(old, new)| pair.new.hit(format!("{old} -> {new}")).change(old, new))
        })
    }
}
