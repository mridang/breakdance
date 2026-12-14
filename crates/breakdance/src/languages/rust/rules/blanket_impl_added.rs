//! Breakage rule `BLANKET_IMPL_ADDED`.

use super::facts::Extension;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A public trait gained a blanket impl, `impl<T: Bound> Trait for T`, that covers every type
/// meeting its bounds.
///
/// Example: `impl<T: Debug> Source for T` is added to `pub trait Source`.
///
/// Why it breaks: a downstream impl of the trait for a type that meets the bounds now conflicts with
/// the blanket impl, so it stops compiling.
///
/// Exceptions: blanket impls the old trait already had, and traits new in the new snapshot.
pub struct BlanketImplAdded;

impl Compare for BlanketImplAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "BLANKET_IMPL_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::ParentAdded],
        message: "public trait {symbol} gained blanket impl {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["trait"])
            .into_iter()
            .flat_map(|p| {
                let added = missing(
                    &Extension::list(p.new, "blanket_implementors"),
                    &Extension::list(p.old, "blanket_implementors"),
                );
                added
                    .into_iter()
                    .map(move |text| Hit::about(p.new, text.clone()).after(text))
            })
            .collect()
    }
}

/// The entries of `list` that `from` does not hold, in order.
pub(crate) fn missing(list: &[String], from: &[String]) -> Vec<String> {
    list.iter().filter(|e| !from.contains(e)).cloned().collect()
}

#[cfg(test)]
#[path = "blanket_impl_added.test.rs"]
mod tests;
