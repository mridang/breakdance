//! Breakage rule `TRAIT_CONSTANT_ADDED`.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// An associated constant without a default value was added to a public trait.
///
/// Example: `const ID: u32;` is added to `pub trait Shape`.
///
/// Why it breaks: every implementor must define the constant.
///
/// Exceptions: constants with a value, and constants the old trait already had.
pub struct TraitConstantAdded;

impl Compare for TraitConstantAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "TRAIT_CONSTANT_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::MemberRequirementAdded],
        message: "public trait {symbol} gained associated constant {detail} without a default",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .added_members(&["trait"])
            .into_iter()
            .filter(|m| m.symbol.source_kind() == "constant" && m.symbol.value().is_none())
            .map(|m| m.hit())
            .collect()
    }
}
