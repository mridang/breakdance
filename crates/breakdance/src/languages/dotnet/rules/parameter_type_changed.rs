//! The review rule for a parameter whose type changes.

use super::facts::api::Api;
use super::facts::{ABSENT, NONE};
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Flags a parameter, matched by name, whose type text changes.
///
/// Old: `void Send(string to)`. New: `void Send(Address to)`.
///
/// Why it needs review: a widened type can be harmless while a narrowed or unrelated type breaks
/// every caller, and the rule cannot tell which.
///
/// Exceptions: parameters whose type text is the same on both sides, and parameters that are not
/// present on both sides.
pub struct ParameterTypeChanged;

impl Compare for ParameterTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_TYPE_CHANGED",
        severity: Severity::Review,
        category: Category::Type,
        codes: &[Code::ParameterTypeChanged],
        message: "{kind} {symbol} changed the type of parameter {param} from {old} to {new}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .api_pairs()
            .into_iter()
            .flat_map(|pair| {
                pair.params_from_old()
                    .into_iter()
                    .filter_map(move |(old, new)| {
                        let new = new.filter(|new| old.type_differs_from(new))?;
                        Some(
                            Hit::at(pair.new)
                                .with("param", old.name())
                                .with("old", old.type_text().unwrap_or(NONE))
                                .with("new", new.type_text().unwrap_or(NONE))
                                .parameter(old.name())
                                .change(
                                    old.type_text().unwrap_or(ABSENT),
                                    new.type_text().unwrap_or(ABSENT),
                                ),
                        )
                    })
            })
            .collect()
    }
}
