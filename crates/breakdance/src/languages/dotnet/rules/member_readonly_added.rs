//! The breakage rule for a field that gains the `readonly` modifier.

use super::facts::api::Api;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;
use crate::ir::vocab::SymbolKind;

/// Catches a field that gains the `readonly` modifier.
///
/// Old: `public int Count;`. New: `public readonly int Count;`.
///
/// Why it breaks users: assignments to the field from outside the type no longer compile.
///
/// Exceptions: fields that were already readonly, and non-field symbols.
pub struct MemberReadonlyAdded;

impl Compare for MemberReadonlyAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "MEMBER_READONLY_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::ModifierAdded],
        message: "{kind} {symbol} became readonly",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .api_pairs()
            .into_iter()
            .filter(|pair| pair.new.is_kind(SymbolKind::Field) && pair.gained_modifier("readonly"))
            .map(|pair| Hit::at(pair.new).modifier("read-only"))
            .collect()
    }
}
