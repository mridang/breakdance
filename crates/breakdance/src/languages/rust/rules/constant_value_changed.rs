//! Breakage rule `CONSTANT_VALUE_CHANGED`.

use super::facts::Transition;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A public constant's value changed.
///
/// Example: `pub const MAX: u32 = 10;` becomes `pub const MAX: u32 = 20;`.
///
/// Why it breaks: constants are inlined into downstream builds, so array sizes and match arms
/// that use the old value no longer agree with the new one.
///
/// Exceptions: constants without a recorded value on either side.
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
            .pairs(&["constant"])
            .into_iter()
            .filter_map(|p| {
                Transition::between(None, p.old.value(), p.new.value())
                    .map(|t| Hit::about(p.new, t.describe()).change(t.before(), t.after()))
            })
            .collect()
    }
}
