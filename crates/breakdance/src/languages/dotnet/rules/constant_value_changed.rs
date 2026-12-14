//! The breakage rule for a `const` field whose written value changes.

use super::facts::ABSENT;
use super::facts::api::Api;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Catches a `const` field whose written value changes.
///
/// Old: `public const int Version = 1;`. New: `public const int Version = 2;`.
///
/// Why it breaks users: `const` values are copied into the callers at compile time, so callers
/// built against the old value keep using it until they are rebuilt.
///
/// Exceptions: constants whose value text is the same on both sides, and constants where one side
/// carries no value.
pub struct ConstantValueChanged;

impl Compare for ConstantValueChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "CONSTANT_VALUE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Value,
        codes: &[Code::ValueChanged],
        message: "{kind} {symbol} changed its constant value",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .api_pairs()
            .into_iter()
            .filter(|pair| pair.new.has_modifier("const") && pair.value_changed())
            .map(|pair| {
                Hit::at(pair.new).change(
                    pair.old.value().unwrap_or(ABSENT),
                    pair.new.value().unwrap_or(ABSENT),
                )
            })
            .collect()
    }
}
