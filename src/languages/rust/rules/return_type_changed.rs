//! Breakage rule `RETURN_TYPE_CHANGED`.

use super::facts::Transition;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};

/// A public function or method changed its declared return type.
///
/// Example: `fn len(&self) -> usize` becomes `fn len(&self) -> u64`.
///
/// Why it breaks: callers that use the old result type no longer compile.
///
/// Exceptions: functions that record no return type on either side.
pub struct ReturnTypeChanged;

impl Compare for ReturnTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "RETURN_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        message: "public {symbol} changed result type: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["function", "method"])
            .into_iter()
            .filter_map(|p| {
                Transition::between(None, p.old.returns(), p.new.returns())
                    .map(|t| Hit::about(p.new, t.describe()))
            })
            .collect()
    }
}
