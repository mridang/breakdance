//! Breakage rule `TRAIT_DEPRECATION_ADDED`.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A public trait was newly marked `#[deprecated]`. Reported for review.
///
/// Example: `#[deprecated]` is added to `pub trait Old`.
///
/// Why review: implementors and users get warnings and must migrate.
///
/// Exceptions: traits that were already deprecated.
pub struct TraitDeprecationAdded;

impl Compare for TraitDeprecationAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "TRAIT_DEPRECATION_ADDED",
        severity: Severity::Review,
        category: Category::Deprecated,
        codes: &[Code::DeclarationDeprecated],
        message: "public trait {symbol} was marked deprecated",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["trait"])
            .into_iter()
            .filter(|p| p.newly_deprecated())
            .map(|p| Hit::named(p.new))
            .collect()
    }
}
