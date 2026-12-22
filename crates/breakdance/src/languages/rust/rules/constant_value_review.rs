//! Breakage rule `CONSTANT_VALUE_REVIEW`.

use super::facts::{Transition, same_value};
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A public constant's value changed. Reported for review.
///
/// Example: `pub const MAX: u32 = 10;` becomes `pub const MAX: u32 = 20;`.
///
/// Why review: constants are inlined into downstream builds, so programs behave differently, but
/// the Cargo SemVer rules do not count a new value as a break, and every use still compiles.
///
/// Exceptions: constants without a recorded value on either side, and a constant whose expression
/// changed but evaluates to the same value: rustdoc writes an expression as `_; // 6u32`, with the
/// evaluated value after the comment, so `6` that became `2 * 3` is not a new value.
pub struct ConstantValueReview;

impl Compare for ConstantValueReview {
    const SPEC: RuleSpec = RuleSpec {
        id: "CONSTANT_VALUE_REVIEW",
        severity: Severity::Review,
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
                    .filter(|t| !same_value(t.before(), t.after()))
                    .map(|t| Hit::about(p.new, t.describe()).change(t.before(), t.after()))
            })
            .collect()
    }
}
