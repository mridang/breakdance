//! The breakage rule for an API member that becomes abstract.

use super::facts::api::Api;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Catches an API member that becomes `abstract`, so every subclass must now implement it.
///
/// Old: `public virtual void Fetch() {}`. New: `public abstract void Fetch();`.
///
/// Why it breaks users: each existing subclass that does not implement `Fetch` no longer
/// compiles.
///
/// Exceptions: members that were already abstract, and members that were not API on the old side.
pub struct ObjectAbstractAdded;

impl Compare for ObjectAbstractAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "OBJECT_ABSTRACT_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::ModifierAdded],
        message: "{kind} {symbol} became abstract",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .api_pairs()
            .into_iter()
            .filter(|pair| pair.gained_modifier("abstract"))
            .map(|pair| Hit::at(pair.new).modifier("abstract"))
            .collect()
    }
}
