//! Breakage rule `PARAMETER_DECLARATION_REMOVED`.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A public function or method dropped parameters from the end of its list.
///
/// Example: `fn scale(x: f64, factor: f64)` becomes `fn scale(x: f64)`.
///
/// Why it breaks: every call that passes the removed argument fails to compile.
///
/// Exceptions: symbols that are not public on both sides.
pub struct ParameterDeclarationRemoved;

impl Compare for ParameterDeclarationRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_DECLARATION_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::ParameterRemoved],
        message: "public {symbol} lost parameter {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["function", "method"])
            .into_iter()
            .flat_map(|p| {
                p.old
                    .params()
                    .iter()
                    .skip(p.new.params().len())
                    .map(move |param| {
                        Hit::about(p.new, param.name().to_string()).parameter(param.name())
                    })
            })
            .collect()
    }
}
