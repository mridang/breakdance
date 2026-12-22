//! Breakage rule `REEXPORT_REMOVED`.

use super::facts::Extension;
use super::object_declaration_removed::ObjectDeclarationRemoved;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A public item is no longer re-exported under a name it had, such as `pub use Square as Sq;`
/// being removed.
///
/// Example: `pub use self::Square as Sq;` is removed from the module that held it.
///
/// Why it breaks: a path that goes through the removed name, such as `use krate::Sq;`, no longer
/// resolves.
///
/// Exceptions: names the item is still re-exported under, names the new snapshot shows as the item
/// itself, as `#[doc(inline)]` does, names a glob re-export of the new snapshot still gives, and items that are no longer public.
pub struct ReexportRemoved;

impl Compare for ReexportRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "REEXPORT_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::DeclarationRemoved],
        message: "public {symbol} is no longer re-exported as {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .public_pairs()
            .into_iter()
            .flat_map(|p| {
                let before = Extension::list(p.old, "reexported_as");
                let after = Extension::list(p.new, "reexported_as");
                dropped(&before, &after)
                    .into_iter()
                    .filter(|name| !ObjectDeclarationRemoved::inlined(change, p.old, name))
                    .filter(|name| !ObjectDeclarationRemoved::globbed(change, p.old, name))
                    .map(move |name| {
                        Hit::about(p.new, name.clone()).member_named("re-export", name)
                    })
            })
            .collect()
    }
}

/// The names the old list gives that the new list no longer gives, in their old order.
pub(crate) fn dropped(before: &[String], after: &[String]) -> Vec<String> {
    before
        .iter()
        .filter(|name| !after.contains(name))
        .cloned()
        .collect()
}

#[cfg(test)]
#[path = "reexport_removed.test.rs"]
mod tests;
