//! The review rule for a field or property whose declared type changes.

use super::facts::api::Api;
use super::facts::{ABSENT, NONE};
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Flags a field or property whose declared type text changes.
///
/// Old: `public int Count { get; }`. New: `public long Count { get; }`.
///
/// Why it needs review: a widened type can be harmless while a narrowed or unrelated type breaks
/// every caller, and the rule cannot tell which.
///
/// Exceptions: symbols whose type text is the same on both sides.
pub struct MemberTypeChanged;

impl Compare for MemberTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "MEMBER_TYPE_CHANGED",
        severity: Severity::Review,
        category: Category::Type,
        codes: &[Code::TypeChanged],
        message: "{kind} {symbol} changed type from {old} to {new}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .api_pairs()
            .into_iter()
            .filter(|pair| pair.type_changed())
            .map(|pair| {
                Hit::at(pair.new)
                    .with("old", pair.old.type_text().unwrap_or(NONE))
                    .with("new", pair.new.type_text().unwrap_or(NONE))
                    .change(
                        pair.old.type_text().unwrap_or(ABSENT),
                        pair.new.type_text().unwrap_or(ABSENT),
                    )
            })
            .collect()
    }
}
