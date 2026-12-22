//! The PARAMETER_VARIADIC_ADDED rule: a public Go function or method gained a trailing variadic
//! parameter.

use super::parameter_required_added::in_interface;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Review rule: a public function or method has a new variadic parameter at the end.
///
/// It catches a public function or method whose new parameter list is the old one plus one variadic
/// parameter. Go has no optional parameters, and a
/// trailing variadic parameter is the way to add one.
///
/// Example: `Opt(a int)` became `Opt(a int, more ...int)`. The rule reports `public
/// example.com/lib.Opt has a new variadic parameter more`.
///
/// It is a review finding and not a breaking one: every call written for the old signature still
/// compiles, since a call may pass no argument for the variadic parameter. Only a function value
/// of the old type, such as the function assigned to a `func(int)` variable, no longer fits, which
/// is why golang.org/x/exp/apidiff lists it as incompatible.
///
/// Exceptions: a variadic parameter added together with others is reported by
/// PARAMETER_REQUIRED_ADDED, and so is one added to an interface method, which every
/// implementation must take.
pub struct ParameterVariadicAdded;

impl Compare for ParameterVariadicAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_VARIADIC_ADDED",
        severity: Severity::Review,
        category: Category::Added,
        codes: &[Code::ParameterVariadicAdded],
        message: "public {symbol} has a new variadic parameter {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .public_pairs()
            .into_iter()
            .filter(|pair| pair.new.is_function_or_method() && !in_interface(change, pair.new))
            .filter_map(|pair| {
                let added = pair.new.params().get(pair.old.params().len()..)?;
                match added {
                    [only] if only.kind() == "variadic" => {
                        Some(Hit::about(pair.new, only.name().to_string()).parameter(only.name()))
                    }
                    _ => None,
                }
            })
            .collect()
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "parameter_variadic_added.test.rs"]
mod tests;
