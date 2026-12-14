//! Breakage rule `ENUM_NONEXHAUSTIVE_ADDED`.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// `#[non_exhaustive]` was added to a public enum.
///
/// Example: `pub enum Kind` gains `#[non_exhaustive]`.
///
/// Why it breaks: exhaustive matches in downstream code stop compiling without a wildcard arm.
///
/// Exceptions: enums that were already non_exhaustive.
pub struct EnumNonexhaustiveAdded;

impl Compare for EnumNonexhaustiveAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "ENUM_NONEXHAUSTIVE_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "public enum {symbol} was marked non_exhaustive",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["enum"])
            .into_iter()
            .filter(|p| p.gained_modifier("non_exhaustive"))
            .map(|p| Hit::named(p.new).modifier("non-exhaustive"))
            .collect()
    }
}
