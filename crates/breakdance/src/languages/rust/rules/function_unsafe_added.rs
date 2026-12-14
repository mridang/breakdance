//! Breakage rule `FUNCTION_UNSAFE_ADDED`.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A public function or method became `unsafe`.
///
/// Example: `pub fn read()` becomes `pub unsafe fn read()`.
///
/// Why it breaks: every call site must now sit inside an `unsafe` block.
///
/// Exceptions: functions that were already unsafe.
pub struct FunctionUnsafeAdded;

impl Compare for FunctionUnsafeAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "FUNCTION_UNSAFE_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::ModifierAdded],
        message: "public function {symbol} became unsafe",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["function", "method"])
            .into_iter()
            .filter(|p| p.gained_modifier("unsafe"))
            .map(|p| Hit::named(p.new).modifier("unsafe"))
            .collect()
    }
}
