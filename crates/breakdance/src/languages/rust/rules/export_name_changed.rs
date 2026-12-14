//! Breakage rule `EXPORT_NAME_CHANGED`.

use super::facts::Extension;
use super::facts::Transition;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A public function or method that is exported under one name changes or loses that name.
///
/// Example: `#[no_mangle] pub extern "C" fn f()` becomes `#[export_name = "g"] pub extern "C" fn
/// f()`, or the `#[export_name]` is removed.
///
/// Why it breaks: C code and other languages link to the exported name, so a caller linked to the
/// old name no longer finds it. A function that was never exported has no name to keep.
pub struct ExportNameChanged;

impl Compare for ExportNameChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "EXPORT_NAME_CHANGED",
        severity: Severity::Breaking,
        category: Category::Signature,
        codes: &[Code::DeclarationRenamed, Code::DeclarationRemoved],
        message: "public {symbol} exported name changed: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["function", "method"])
            .into_iter()
            .filter_map(|p| {
                let before = Extension::list(p.old, "exported_name").into_iter().next()?;
                let after = Extension::list(p.new, "exported_name").into_iter().next();
                let code = if after.is_some() {
                    Code::DeclarationRenamed
                } else {
                    Code::DeclarationRemoved
                };
                let fact_after = after.clone().unwrap_or_else(|| "(none)".to_string());
                let shown = after.unwrap_or_else(|| "none".to_string());
                Transition::between(None, Some(&before), Some(&shown)).map(|t| {
                    Hit::about(p.new, t.describe())
                        .code(code)
                        .change(before.clone(), fact_after)
                })
            })
            .collect()
    }
}
