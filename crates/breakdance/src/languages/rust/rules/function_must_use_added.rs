//! Breakage rule `FUNCTION_MUST_USE_ADDED`.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A public function or method gained `#[must_use]`. Reported for review.
///
/// Example: `pub fn load() -> Config` becomes `#[must_use] pub fn load() -> Config`.
///
/// Why review: callers that drop the result now get a compiler warning, and a build with
/// `deny(warnings)` fails. The call still compiles, so the change is not a hard break.
///
/// Exceptions: items that were already `#[must_use]`, whether or not they gave a message, and
/// items whose attribute is not written on either side. The attribute comes from the source page
/// of the file, since the item page leaves it out of its declaration.
pub struct FunctionMustUseAdded;

impl Compare for FunctionMustUseAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "FUNCTION_MUST_USE_ADDED",
        severity: Severity::Review,
        category: Category::Added,
        codes: &[Code::ModifierAdded],
        message: "public {symbol} gained #[must_use]",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["function", "method"])
            .into_iter()
            .filter(|p| p.gained_modifier("must_use"))
            .map(|p| Hit::named(p.new).modifier("must-use"))
            .collect()
    }
}
