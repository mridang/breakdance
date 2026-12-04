//! The RETURN_TYPE_CHANGED rule: a public Go function or method changed its result type.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;

/// Breaking rule: a public function or method has a different result type, or no longer has one.
///
/// It catches a public symbol with a recorded return type whose return type is different in the
/// new snapshot, or is missing there. A symbol that never had a return type is not reported.
///
/// Example: `Count() int` became `Count() int64`. The rule reports
/// `public example.com/lib.Count changed result type: int -> int64`.
///
/// It breaks users because callers that store or compare the result no longer type-check.
///
/// Exceptions: a return type that is unchanged is not reported.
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
            .public_pairs()
            .into_iter()
            .filter_map(|pair| {
                pair.return_change()
                    .map(|detail| Hit::about(pair.new, detail))
            })
            .collect()
    }
}
