//! Breakage rule `VARIANT_DEPRECATION_ADDED`.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// An enum variant was newly marked `#[deprecated]`. Reported for review.
///
/// Example: `#[deprecated]` is added to `Repr::A`.
///
/// Why review: matches on the variant get warnings and must migrate.
///
/// Exceptions: variants that were already deprecated.
pub struct VariantDeprecationAdded;

impl Compare for VariantDeprecationAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "VARIANT_DEPRECATION_ADDED",
        severity: Severity::Review,
        category: Category::Deprecated,
        codes: &[Code::DeclarationDeprecated],
        message: "public enum variant {symbol} was marked deprecated",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["enum_case"])
            .into_iter()
            .filter(|p| p.newly_deprecated())
            .map(|p| Hit::named(p.new))
            .collect()
    }
}
