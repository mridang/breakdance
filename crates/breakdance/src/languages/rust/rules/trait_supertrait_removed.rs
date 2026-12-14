//! Breakage rule `TRAIT_SUPERTRAIT_REMOVED`.

use super::facts::WrittenType;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A public trait lost a supertrait it had.
///
/// Example: `pub trait Shape: Debug` becomes `pub trait Shape`.
///
/// Why it breaks: code that relied on the bound, such as calling `Debug` methods on a `dyn Shape`,
/// stops compiling.
///
/// Exceptions: supertraits still listed in the new snapshot, matched by last path segment.
pub struct TraitSupertraitRemoved;

impl Compare for TraitSupertraitRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "TRAIT_SUPERTRAIT_REMOVED",
        severity: Severity::Breaking,
        category: Category::Supertype,
        codes: &[Code::ParentRemoved],
        message: "public trait {symbol} lost supertrait {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["trait"])
            .into_iter()
            .flat_map(|p| {
                p.lost_relations("extends", WrittenType::key)
                    .into_iter()
                    .map(move |text| Hit::about(p.new, text.to_string()).before(text))
            })
            .collect()
    }
}
