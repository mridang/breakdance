//! The review rule for a symbol whose type parameter names or count change.

use super::facts::ABSENT;
use super::facts::api::Api;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::taxonomy::Code;

/// Flags a symbol whose type parameter names or count change.
///
/// Old: `public class Box<T>`. New: `public class Box<TItem>`.
///
/// Why it needs review: a rename alone is harmless to callers, while an added or removed type
/// parameter changes how the type is written and may break every use.
///
/// Exceptions: symbols whose type parameter names are the same on both sides.
pub struct GenericParametersChanged;

impl Compare for GenericParametersChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "GENERIC_PARAMETERS_CHANGED",
        severity: Severity::Review,
        category: Category::Type,
        codes: &[Code::TypeGenericsChanged],
        message: "{kind} {symbol} changed its type parameters",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .api_pairs()
            .into_iter()
            .filter(|pair| pair.type_param_names_changed())
            .map(|pair| {
                let names = |symbol: &Symbol| {
                    let names = symbol.shape().type_param_names();
                    if names.is_empty() {
                        ABSENT.to_string()
                    } else {
                        names.join(", ")
                    }
                };
                Hit::at(pair.new).change(names(pair.old), names(pair.new))
            })
            .collect()
    }
}
