//! Breakage rule `BLANKET_IMPL_REMOVED`.

use super::blanket_impl_added::missing;
use super::facts::Extension;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A public trait lost a blanket impl that the old version had.
///
/// Example: `impl<T: Debug> Source for T` is removed from `pub trait Source`.
///
/// Why it breaks: code downstream that relies on the blanket impl, such as a call to a method of the
/// trait on a type that met its bounds, no longer compiles.
///
/// Exceptions: blanket impls the new trait still has.
pub struct BlanketImplRemoved;

impl Compare for BlanketImplRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "BLANKET_IMPL_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::ParentRemoved],
        message: "public trait {symbol} lost blanket impl {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["trait"])
            .into_iter()
            .flat_map(|p| {
                let removed = missing(
                    &Extension::list(p.old, "blanket_implementors"),
                    &Extension::list(p.new, "blanket_implementors"),
                );
                removed
                    .into_iter()
                    .map(move |text| Hit::about(p.new, text.clone()).before(text))
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "blanket_impl_removed.test.rs"]
mod tests;
