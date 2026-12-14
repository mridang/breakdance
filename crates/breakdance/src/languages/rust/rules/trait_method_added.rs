//! Breakage rule `TRAIT_METHOD_ADDED`.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// A method without a default body was added to a public trait.
///
/// Example: `fn area(&self) -> f64;` is added to `pub trait Shape`.
///
/// Why it breaks: every implementor must write the new method.
///
/// Exceptions: methods with a default body, and methods the old trait already had.
pub struct TraitMethodAdded;

impl Compare for TraitMethodAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "TRAIT_METHOD_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::MemberRequirementAdded],
        message: "public trait {symbol} gained required method {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .added_members(&["trait"])
            .into_iter()
            .filter(|m| m.symbol.is_function_or_method() && !m.symbol.has_modifier("default"))
            .map(|m| m.hit())
            .collect()
    }
}
