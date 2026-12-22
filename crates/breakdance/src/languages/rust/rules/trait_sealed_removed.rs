//! Breakage rule `TRAIT_SEALED_REMOVED`.

use super::facts::WrittenType;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A public trait lost a crate-path supertrait whose name the old snapshot does not define.
/// Reported for review.
///
/// Example: `pub trait Api: private::Sealed {}` becomes `pub trait Api {}`.
///
/// Why review: downstream crates may now implement the trait, which can conflict with future
/// additions.
///
/// Exceptions: supertraits still listed in the new snapshot, and non-crate paths.
pub struct TraitSealedRemoved;

impl Compare for TraitSealedRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "TRAIT_SEALED_REMOVED",
        severity: Severity::Review,
        category: Category::Modifier,
        codes: &[Code::ModifierRemoved],
        message: "public trait {symbol} lost sealing supertrait {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["trait"])
            .into_iter()
            .flat_map(|p| {
                p.lost_relations("extends", WrittenType::key)
                    .into_iter()
                    .map(WrittenType::new)
                    .filter(move |t| t.is_crate_path() && !change.base().has_name(t.name()))
                    .map(move |t| Hit::about(p.new, t.text().to_string()).modifier("sealed"))
            })
            .collect()
    }
}
