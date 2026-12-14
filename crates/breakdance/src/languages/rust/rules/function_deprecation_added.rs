//! Breakage rule `FUNCTION_DEPRECATION_ADDED`.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A free function was newly marked `#[deprecated]`. Reported for review.
///
/// Example: `#[deprecated]` is added to `pub fn old()`.
///
/// Why review: callers get warnings and must migrate.
///
/// Exceptions: functions that were already deprecated.
pub struct FunctionDeprecationAdded;

impl Compare for FunctionDeprecationAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "FUNCTION_DEPRECATION_ADDED",
        severity: Severity::Review,
        category: Category::Deprecated,
        codes: &[Code::DeclarationDeprecated],
        message: "public function {symbol} was marked deprecated",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["function"])
            .into_iter()
            .filter(|p| p.newly_deprecated())
            .map(|p| Hit::named(p.new))
            .collect()
    }
}
