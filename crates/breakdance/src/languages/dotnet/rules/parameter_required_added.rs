//! The breakage rule for a new required parameter that an existing overload gains.

use super::facts::api::Api;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Catches a new required parameter that the old overload did not have.
///
/// Old: `void Send(string to)`. New: `void Send(string to, int retries)`.
///
/// Why it breaks users: every existing call `Send(to)` now fails to compile.
///
/// Exceptions: optional parameters (with a default value), and parameters of a member that was not
/// API on the old side.
pub struct ParameterRequiredAdded;

impl Compare for ParameterRequiredAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_REQUIRED_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::ParameterAdded],
        message: "{kind} {symbol} gained the required parameter {param}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .api_pairs()
            .into_iter()
            .flat_map(|pair| {
                pair.params_from_new()
                    .into_iter()
                    .filter(|(old, new)| old.is_none() && !new.is_optional())
                    .map(move |(_, new)| {
                        Hit::at(pair.new)
                            .with("param", new.name())
                            .parameter(new.name())
                    })
            })
            .collect()
    }
}
