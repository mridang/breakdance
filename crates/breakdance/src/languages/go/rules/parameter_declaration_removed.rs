//! The PARAMETER_DECLARATION_REMOVED rule: a public Go function or method lost trailing parameters.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Breaking rule: a public function or method has fewer parameters in the new snapshot.
///
/// It catches a public function or method whose new parameter list is shorter than the old one.
/// The report lists the trailing parameters that disappeared.
///
/// Example: `Open(name string, flag int)` became `Open(name string)`. The rule reports
/// `public example.com/lib.Open removed parameter flag: int`.
///
/// It breaks users because any call that passes the removed argument no longer compiles.
///
/// Exceptions: a symbol that is not a function or method is ignored, and a function whose
/// parameter count is unchanged is not reported.
pub struct ParameterDeclarationRemoved;

impl Compare for ParameterDeclarationRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_DECLARATION_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::ParameterRemoved],
        message: "public {symbol} removed parameter {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .public_pairs()
            .into_iter()
            .filter(|pair| {
                pair.new.is_function_or_method()
                    && pair.new.params().len() < pair.old.params().len()
            })
            .map(|pair| {
                let from = pair.new.params().len();
                let detail = pair.old.describe_params_from(from);
                let removed = pair.old.params()[from..]
                    .iter()
                    .map(|param| param.name())
                    .collect::<Vec<_>>()
                    .join(", ");
                Hit::about(pair.new, detail).parameter(removed)
            })
            .collect()
    }
}
