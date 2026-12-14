//! Breakage rule `REPR_TRANSPARENT_REMOVED`.

use super::facts::Extension;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A public struct, enum or union stops being `#[repr(transparent)]`.
///
/// Example: `#[repr(transparent)] pub struct Meters(f64)` becomes `pub struct Meters(f64)`.
///
/// Why it breaks: the layout guarantee is gone, so code that relies on the type having the same
/// layout as its one field, such as transmuting it, no longer holds.
pub struct ReprTransparentRemoved;

impl Compare for ReprTransparentRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "REPR_TRANSPARENT_REMOVED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::ModifierRemoved],
        message: "public {symbol} {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["struct", "enum", "union"])
            .into_iter()
            .filter(|p| {
                Self::lost(
                    &Extension::list(p.old, "repr"),
                    &Extension::list(p.new, "repr"),
                )
            })
            .map(|p| {
                Hit::about(p.new, "is no longer repr(transparent)".into()).modifier("transparent")
            })
            .collect()
    }
}

impl ReprTransparentRemoved {
    /// Whether the old representation is transparent and the new one is not.
    pub(crate) fn lost(old: &[String], new: &[String]) -> bool {
        old.iter().any(|r| r == "transparent") && !new.iter().any(|r| r == "transparent")
    }
}

#[cfg(test)]
#[path = "repr_transparent_removed.test.rs"]
mod tests;
