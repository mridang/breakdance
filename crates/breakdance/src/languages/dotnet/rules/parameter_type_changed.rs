//! The breakage rule for a parameter whose type changes.

use super::facts::api::Api;
use super::facts::param::Passing;
use super::facts::widen::argument_widens;
use super::facts::{ABSENT, NONE};
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::param::Param;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Flags a parameter, matched by name, whose type text changes.
///
/// Old: `void Send(string to)`. New: `void Send(Address to)`.
///
/// Why it breaks users: a call that passes the old type stops compiling when the new type does not
/// accept it.
///
/// Exceptions: parameters whose type text is the same on both sides, parameters that are not
/// present on both sides, and by-value parameters whose new type accepts every value of the old
/// one through an implicit conversion, such as `int` to `long`.
pub struct ParameterTypeChanged;

impl Compare for ParameterTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_TYPE_CHANGED",
        severity: Severity::Breaking,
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
                        let by_value = |param: &Param| {
                            !param.is_by_ref()
                                && param.kind() != "out"
                                && param.kind() != "variadic"
                        };
                        if by_value(old)
                            && by_value(new)
                            && argument_widens(old.written_type(), new.written_type())
                        {
                            return None;
                        }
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
