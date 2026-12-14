//! Breakage rule `ENUM_NONEXHAUSTIVE_REMOVED`.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// `#[non_exhaustive]` was removed from a public enum. Reported for review.
///
/// Example: `#[non_exhaustive]` is removed from `pub enum Kind`.
///
/// Why review: downstream wildcard arms may become unreachable, and new variants can now break
/// exhaustive matches.
///
/// Exceptions: enums still marked non_exhaustive in the new snapshot.
pub struct EnumNonexhaustiveRemoved;

impl Compare for EnumNonexhaustiveRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "ENUM_NONEXHAUSTIVE_REMOVED",
        severity: Severity::Review,
        category: Category::Modifier,
        codes: &[Code::ModifierRemoved],
        message: "public enum {symbol} is no longer non_exhaustive",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["enum"])
            .into_iter()
            .filter(|p| p.lost_modifier("non_exhaustive"))
            .map(|p| Hit::named(p.new).modifier("non-exhaustive"))
            .collect()
    }
}
