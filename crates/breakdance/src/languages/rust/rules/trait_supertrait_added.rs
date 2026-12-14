//! Breakage rule `TRAIT_SUPERTRAIT_ADDED`.

use super::facts::WrittenType;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A public trait that exists on both sides gained a supertrait.
///
/// Example: `pub trait Shape {}` becomes `pub trait Shape: Debug {}`.
///
/// Why it breaks: every implementor must now also implement the new supertrait, so existing
/// impls stop compiling.
///
/// Exceptions: a supertrait the old trait already listed, and traits new in the new snapshot.
pub struct TraitSupertraitAdded;

impl Compare for TraitSupertraitAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "TRAIT_SUPERTRAIT_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::ParentAdded],
        message: "public trait {symbol} gained supertrait {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["trait"])
            .into_iter()
            .flat_map(|p| {
                p.gained_relations("extends", WrittenType::key)
                    .into_iter()
                    .map(move |text| Hit::about(p.new, text.to_string()).after(text))
            })
            .collect()
    }
}
