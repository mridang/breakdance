//! The breakage rule for an optional parameter that becomes required.

use super::facts::api::Api;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Catches an optional parameter that becomes required on the new side.
///
/// Old: `void Connect(string host, int port = 80)`. New: `void Connect(string host, int port)`.
///
/// Why it breaks users: calls that relied on the default value no longer compile.
///
/// Exceptions: a parameter that was already required, and one that is new (see
/// `PARAMETER_REQUIRED_ADDED`).
pub struct ParameterRequiredChanged;

impl Compare for ParameterRequiredChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_REQUIRED_CHANGED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ParameterMadeRequired],
        message: "{kind} {symbol} made the parameter {param} required",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.changed_params(
            |old, new| old.is_optional() && !new.is_optional(),
            |hit, _, _| hit,
        )
    }
}
