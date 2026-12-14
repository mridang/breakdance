//! The CONSTANT_VALUE_CHANGED rule: a public Go constant has a different value.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Breaking rule: a public constant is in both snapshots with two different recorded values.
///
/// It catches a public constant whose value text in the new snapshot differs from the old one.
/// A constant with no recorded value on either side is never reported.
///
/// Example: `MaxSize` was `1024` and is now `2048`. The rule reports
/// `public MaxSize changed value: 1024 -> 2048`.
///
/// It breaks users because code that depends on the old value, such as a buffer size or a
/// protocol number, now behaves differently without any compile error.
///
/// Exceptions: a constant whose value is the same on both sides is not reported.
pub struct ConstantValueChanged;

impl Compare for ConstantValueChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "CONSTANT_VALUE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Value,
        codes: &[Code::ValueChanged],
        message: "public {symbol} changed value: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .public_pairs()
            .into_iter()
            .filter(|pair| pair.old.is_constant() && pair.new.is_constant())
            .filter(|pair| pair.value_changed())
            .map(|pair| {
                Hit::about(pair.new, pair.value_transition()).change(
                    pair.old.value().unwrap_or("(none)"),
                    pair.new.value().unwrap_or("(none)"),
                )
            })
            .collect()
    }
}
