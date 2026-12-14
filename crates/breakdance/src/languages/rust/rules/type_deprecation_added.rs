//! Breakage rule `TYPE_DEPRECATION_ADDED`.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A public struct, enum, union or type alias was newly marked `#[deprecated]`.
/// Reported for review.
///
/// Example: `#[deprecated]` is added to `pub struct Old`.
///
/// Why review: downstream code gets warnings and must migrate; a person decides whether the
/// deprecation is intended.
///
/// Exceptions: types that were already deprecated.
pub struct TypeDeprecationAdded;

impl Compare for TypeDeprecationAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "TYPE_DEPRECATION_ADDED",
        severity: Severity::Review,
        category: Category::Deprecated,
        codes: &[Code::DeclarationDeprecated],
        message: "public type {symbol} was marked deprecated",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["struct", "enum", "union", "type_alias"])
            .into_iter()
            .filter(|p| p.newly_deprecated())
            .map(|p| Hit::named(p.new))
            .collect()
    }
}
