//! Breakage rule `AUTO_TRAIT_IMPL_REMOVED`.

use super::facts::Extension;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A public struct, enum or union gains a negative auto-trait impl, so it no longer implements an
/// auto trait such as `Send`, `UnwindSafe` or `Sized` that it did before.
///
/// Example: a struct holding a `RefCell` loses `RefUnwindSafe` when it stops wrapping the cell in
/// `AssertUnwindSafe`, which the page shows as `impl !RefUnwindSafe`.
///
/// Why it breaks: a bound that asks for the auto trait, such as a generic `T: Send`, no longer
/// accepts the type.
pub struct AutoTraitImplRemoved;

impl Compare for AutoTraitImplRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "AUTO_TRAIT_IMPL_REMOVED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::ParentRemoved],
        message: "public {symbol} no longer implements {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["struct", "enum", "union"])
            .into_iter()
            .filter_map(|p| {
                let before = Extension::list(p.old, "auto_traits_negative");
                let after = Extension::list(p.new, "auto_traits_negative");
                let gained: Vec<String> = after
                    .into_iter()
                    .filter(|name| !before.contains(name))
                    .collect();
                (!gained.is_empty()).then(|| {
                    let names = gained.join(", ");
                    Hit::about(p.new, names.clone()).before(names)
                })
            })
            .collect()
    }
}
