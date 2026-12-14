//! The breakage rule for a new bound on an existing type parameter.

use super::facts::api::Api;
use super::facts::{ABSENT, describe_type_param};
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Catches a new bound on an existing type parameter, matched by name.
///
/// Old: `public class Box<T>`. New: `public class Box<T> where T : IDisposable`.
///
/// Why it breaks users: an existing `Box<Stream>` or `Box<int>` no longer satisfies the constraint.
///
/// Exceptions: a bound that was already present, and type parameters whose count or names change
/// (those are reported by `GENERIC_PARAMETERS_CHANGED`).
pub struct GenericConstraintAdded;

impl Compare for GenericConstraintAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "GENERIC_CONSTRAINT_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::TypeGenericsChanged],
        message: "{kind} {symbol} added a constraint to the type parameter {type_param}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .api_pairs()
            .into_iter()
            .flat_map(|pair| {
                pair.added_bounds().into_iter().map(move |param| {
                    let before = pair
                        .old
                        .shape()
                        .type_params()
                        .iter()
                        .find(|old| old.name() == param.name())
                        .map_or(ABSENT.to_string(), describe_type_param);
                    Hit::at(pair.new)
                        .with("type_param", param.name())
                        .change(before, describe_type_param(param))
                })
            })
            .collect()
    }
}
