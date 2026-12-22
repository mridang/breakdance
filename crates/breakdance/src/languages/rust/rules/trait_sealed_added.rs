//! Breakage rule `TRAIT_SEALED_ADDED`.

use super::facts::WrittenType;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A public trait gained a supertrait written as a crate path whose name the new snapshot does not
/// define, so only the crate itself can implement the trait.
///
/// Example: `pub trait Api: private::Sealed {}` is added to a trait with no supertrait.
///
/// Why it breaks: downstream crates can no longer implement the trait.
///
/// Exceptions: std, core and alloc paths, supertraits the old trait already had, and names the new
/// snapshot defines. Private-in-public traits such as `Sealed` are not emitted by the adapter.
pub struct TraitSealedAdded;

impl Compare for TraitSealedAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "TRAIT_SEALED_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "public trait {symbol} became sealed by supertrait {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["trait"])
            .into_iter()
            .flat_map(|p| {
                p.gained_relations("extends", WrittenType::key)
                    .into_iter()
                    .map(WrittenType::new)
                    .filter(move |t| t.is_crate_path() && !change.head().has_name(t.name()))
                    .map(move |t| Hit::about(p.new, t.text().to_string()).modifier("sealed"))
            })
            .collect()
    }
}
