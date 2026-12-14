//! The breakage rule for a property that loses the setter callers used.

use super::facts::api::Api;
use super::facts::member::Member;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Catches a property whose public or protected setter is removed or made private.
///
/// Old: `public string Name { get; set; }`. New: `public string Name { get; }`.
///
/// Why it breaks users: assignments such as `client.Name = "x"` no longer compile.
///
/// Exceptions: a setter that was already non-API (private or internal), and a property that
/// keeps an API setter.
pub struct PropertySetterRemoved;

impl Compare for PropertySetterRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "PROPERTY_SETTER_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::ModifierAdded],
        message: "{kind} {symbol} lost its setter",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .api_pairs()
            .into_iter()
            .filter(|pair| pair.old.has_api_setter() && !pair.new.has_api_setter())
            .map(|pair| Hit::at(pair.new).modifier("read-only"))
            .collect()
    }
}
