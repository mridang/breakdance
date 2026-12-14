//! The breakage rule for a parameter whose kind changes between a value and a variadic form.

use super::facts::api::Api;
use super::facts::param::Passing;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Catches a parameter whose kind changes between a value and a variadic (`params`) form.
///
/// Old: `void Log(string message)`. New: `void Log(params string[] messages)`.
///
/// Why it breaks users: the call shape the caller wrote no longer binds to the parameter the
/// same way.
///
/// Exceptions: changes that involve `ref` or `out` passing, which are reported by
/// `PARAMETER_REFERENCE_CHANGED`.
pub struct ParameterKindChanged;

impl Compare for ParameterKindChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_KIND_CHANGED",
        severity: Severity::Breaking,
        category: Category::Signature,
        codes: &[Code::ParameterPassingChanged],
        message: "{kind} {symbol} changed the kind of parameter {param}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.changed_params(
            |old, new| old.changed_kind_by_value(new),
            |hit, old, new| hit.change(old.passing_word(), new.passing_word()),
        )
    }
}
