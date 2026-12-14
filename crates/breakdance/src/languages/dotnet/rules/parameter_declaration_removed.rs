//! The breakage rule for a parameter that a new overload no longer has.

use super::facts::api::Api;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Flags a parameter, matched by name, that the new overload no longer has.
///
/// Old: `void Send(string to, int retries)`. New: `void Send(string to)`.
///
/// Why it breaks users: callers that pass the argument stop compiling, whether or not the method
/// still used it.
///
/// Exceptions: a parameter that is still present under the same name on the new side.
pub struct ParameterDeclarationRemoved;

impl Compare for ParameterDeclarationRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_DECLARATION_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::ParameterRemoved],
        message: "{kind} {symbol} removed parameter {param}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .api_pairs()
            .into_iter()
            .flat_map(|pair| {
                pair.params_from_old()
                    .into_iter()
                    .filter(|(_, new)| new.is_none())
                    .map(move |(old, _)| {
                        Hit::at(pair.new)
                            .with("param", old.name())
                            .parameter(old.name())
                    })
            })
            .collect()
    }
}
