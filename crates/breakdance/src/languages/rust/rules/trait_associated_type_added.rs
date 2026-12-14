//! Breakage rule `TRAIT_ASSOCIATED_TYPE_ADDED`.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// An associated type without a default was added to a public trait.
///
/// Example: `type Unit;` is added to `pub trait Source`.
///
/// Why it breaks: every implementor must now name the associated type, so existing impls stop
/// compiling.
///
/// Exceptions: associated types the old trait already had, and associated types with a default.
pub struct TraitAssociatedTypeAdded;

impl Compare for TraitAssociatedTypeAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "TRAIT_ASSOCIATED_TYPE_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::MemberRequirementAdded],
        message: "public trait {symbol} gained associated type {detail} without a default",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .added_members(&["trait"])
            .into_iter()
            .filter(|m| is_required_type(m.symbol.source_kind(), m.symbol.type_text()))
            .map(|m| m.hit())
            .collect()
    }
}

/// Whether a trait member is an associated type with no default: its kind is a type alias and it
/// records no written type.
pub(crate) fn is_required_type(source_kind: &str, type_text: Option<&str>) -> bool {
    source_kind == "type_alias" && type_text.is_none()
}

#[cfg(test)]
#[path = "trait_associated_type_added.test.rs"]
mod tests;
