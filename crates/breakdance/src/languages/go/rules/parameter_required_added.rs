//! The PARAMETER_REQUIRED_ADDED rule: a public Go function or method gained a required parameter.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Breaking rule: a public function or method has more parameters in the new snapshot.
///
/// It catches a public function or method whose new parameter list is longer than the old one.
/// Go has no optional parameters, so every added parameter is required. The report lists the
/// parameters that were added at the end.
///
/// Example: `Dial(addr string)` became `Dial(addr string, timeout int)`. The rule reports
/// `public example.com/lib.Dial added required parameter timeout: int`.
///
/// It breaks users because every existing call passes too few arguments and stops compiling.
///
/// Exceptions: a symbol that is not a function or method is ignored, and a function whose
/// parameter count is unchanged is not reported.
pub struct ParameterRequiredAdded;

impl Compare for ParameterRequiredAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_REQUIRED_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::ParameterAdded],
        message: "public {symbol} added required parameter {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .public_pairs()
            .into_iter()
            .filter(|pair| {
                pair.new.is_function_or_method()
                    && pair.new.params().len() > pair.old.params().len()
            })
            .map(|pair| {
                let from = pair.old.params().len();
                let detail = pair.new.describe_params_from(from);
                let added = pair.new.params()[from..]
                    .iter()
                    .map(|param| param.name())
                    .collect::<Vec<_>>()
                    .join(", ");
                Hit::about(pair.new, detail).parameter(added)
            })
            .collect()
    }
}
