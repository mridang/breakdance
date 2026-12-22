//! Breakage rule `PARAMETER_TYPE_CHANGED`.

use super::facts::{
    Transition, implementable, relaxed_argument, same_with_owner, same_written, widened_argument,
};
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A parameter at the same position of a public function or method changed its written type.
///
/// Example: `fn scale(x: f64)` becomes `fn scale(x: f32)`.
///
/// Why it breaks: callers that pass the old type no longer compile.
///
/// Exceptions: changes where either snapshot records no written type, and, outside a trait, a
/// parameter that names its owner as `Self`, and a parameter that accepts everything it accepted: `&mut T` that became `&T`, a dropped `Send` or `Sync` bound, or
/// a `'static` reference that became any reference.
pub struct ParameterTypeChanged;

impl Compare for ParameterTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::ParameterTypeChanged],
        message: "public {symbol} changed parameter {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["function", "method"])
            .into_iter()
            .flat_map(|p| {
                let relaxable = !implementable(change, p.new);
                p.old
                    .params()
                    .iter()
                    .zip(p.new.params())
                    .filter_map(move |(from, to)| {
                        let (before, after) =
                            (from.type_text().unwrap_or(""), to.type_text().unwrap_or(""));
                        if same_written(p.old, p.new, before, after)
                            || (relaxable && same_with_owner(p.old, p.new, before, after))
                            || widened_argument(before, after)
                            || (relaxable && relaxed_argument(before, after))
                        {
                            return None;
                        }
                        Transition::between(Some(from.name()), from.type_text(), to.type_text())
                            .map(|t| {
                                Hit::about(p.new, t.describe())
                                    .code(Code::ParameterTypeChanged)
                                    .parameter(from.name())
                                    .change(t.before(), t.after())
                            })
                    })
            })
            .collect()
    }
}
