//! The breakage rule for a parameter whose written default value changes.

use super::facts::ABSENT;
use super::facts::api::Api;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Catches a parameter whose written default value changes.
///
/// Old: `void Retry(int times = 3)`. New: `void Retry(int times = 5)`.
///
/// Why it breaks users: calls that omit the argument now run with a different value, which is
/// silent behaviour change rather than a compile error.
///
/// Exceptions: a parameter that gains or loses its default (see `PARAMETER_REQUIRED_CHANGED`),
/// and parameters whose default text is the same on both sides.
pub struct ParameterDefaultChanged;

impl Compare for ParameterDefaultChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_DEFAULT_CHANGED",
        severity: Severity::Breaking,
        category: Category::Value,
        codes: &[Code::DefaultChanged],
        message: "{kind} {symbol} changed the default of parameter {param}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.changed_params(
            |old, new| old.default_differs_from(new),
            |hit, old, new| {
                hit.change(
                    old.default_text().unwrap_or(ABSENT),
                    new.default_text().unwrap_or(ABSENT),
                )
            },
        )
    }
}
