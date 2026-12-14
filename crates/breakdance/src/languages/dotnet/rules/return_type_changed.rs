//! The breakage rule for a method whose return type changes.

use super::facts::api::Api;
use super::facts::{ABSENT, NONE};
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Flags a method whose return type changes.
///
/// Old: `public int Count()`. New: `public long Count()`.
///
/// Why it breaks users: callers that assign the result to the old type stop compiling, even when
/// they only pass it on to another method that accepts the old type.
///
/// Exceptions: symbols whose signature is the same on both sides, and a symbol that gains a
/// signature, which is not a return change.
pub struct ReturnTypeChanged;

impl Compare for ReturnTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "RETURN_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::ReturnTypeChanged],
        message: "{kind} {symbol} changed return type from {old} to {new}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .api_pairs()
            .into_iter()
            .filter(|pair| pair.returns_differ())
            .map(|pair| {
                Hit::at(pair.new)
                    .with("old", pair.old.returns().unwrap_or(NONE))
                    .with("new", pair.new.returns().unwrap_or(NONE))
                    .change(
                        pair.old.returns().unwrap_or(ABSENT),
                        pair.new.returns().unwrap_or(ABSENT),
                    )
            })
            .collect()
    }
}
