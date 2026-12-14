//! Breakage rule `PARAMETER_REQUIRED_ADDED`.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A public function or method gained a parameter. Every Rust parameter is required.
///
/// Example: `fn scale(x: f64)` becomes `fn scale(x: f64, factor: f64)`.
///
/// Why it breaks: every existing call omits the new argument and stops compiling.
///
/// Exceptions: symbols that are not public on both sides, and parameters already present.
pub struct ParameterRequiredAdded;

impl Compare for ParameterRequiredAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_REQUIRED_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::ParameterAdded],
        message: "public {symbol} gained required parameter {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["function", "method"])
            .into_iter()
            .flat_map(|p| {
                p.new
                    .params()
                    .iter()
                    .skip(p.old.params().len())
                    .map(move |param| {
                        Hit::about(p.new, param.name().to_string()).parameter(param.name())
                    })
            })
            .collect()
    }
}
