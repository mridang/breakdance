//! The breakage rule for a parameter that starts or stops being passed by reference.

use super::facts::api::Api;
use super::facts::param::Passing;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Catches a parameter that starts or stops being passed by reference (`ref`, `out`).
///
/// Old: `bool TryParse(string s, int value)`. New: `bool TryParse(string s, ref int value)`.
///
/// Why it breaks users: the call site must now pass the argument by reference, so existing calls
/// no longer compile.
///
/// Exceptions: a parameter whose passing mode is the same on both sides.
pub struct ParameterReferenceChanged;

impl Compare for ParameterReferenceChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_REFERENCE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ParameterPassingChanged],
        message: "{kind} {symbol} changed how it passes parameter {param}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.changed_params(
            |old, new| old.changed_passing(new),
            |hit, old, new| hit.change(old.passing_word(), new.passing_word()),
        )
    }
}
