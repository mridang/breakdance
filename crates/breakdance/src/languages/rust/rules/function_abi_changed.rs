//! Breakage rule `FUNCTION_ABI_CHANGED`.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// The extern ABI of a public function or method changed: an `extern` word was added or removed.
///
/// Example: `pub fn f()` becomes `pub extern "C" fn f()`.
///
/// Why it breaks: callers that use the old calling convention break, and function pointers no
/// longer match.
///
/// Exceptions: changes to other modifiers, which other rules report.
pub struct FunctionAbiChanged;

impl Compare for FunctionAbiChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "FUNCTION_ABI_CHANGED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::AbiChanged],
        message: "public function {symbol} changed ABI: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["function", "method"])
            .into_iter()
            .flat_map(|p| {
                p.changed_modifiers()
                    .into_iter()
                    .filter(|word| word.starts_with("extern"))
                    .map(move |word| {
                        let hit = Hit::about(p.new, word.to_string());
                        if p.old.has_modifier(word) {
                            hit.change(word, "(none)")
                        } else {
                            hit.change("(none)", word)
                        }
                    })
            })
            .collect()
    }
}
