//! Breakage rule `FUNCTION_UNSAFE_REMOVED`.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A public function or method stopped being `unsafe`. Reported for review.
///
/// Example: `pub unsafe fn read()` becomes `pub fn read()`.
///
/// Why review: `unsafe` blocks around its calls become unnecessary, and the function may need
/// its safety documentation revised.
///
/// Exceptions: functions still unsafe in the new snapshot.
pub struct FunctionUnsafeRemoved;

impl Compare for FunctionUnsafeRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "FUNCTION_UNSAFE_REMOVED",
        severity: Severity::Review,
        category: Category::Modifier,
        codes: &[Code::ModifierRemoved],
        message: "public function {symbol} is no longer unsafe",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["function", "method"])
            .into_iter()
            .filter(|p| p.lost_modifier("unsafe"))
            .map(|p| Hit::named(p.new).modifier("unsafe"))
            .collect()
    }
}
