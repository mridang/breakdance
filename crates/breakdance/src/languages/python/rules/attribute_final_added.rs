//! ATTRIBUTE_FINAL_ADDED: a class attribute gains `Final`.

use super::prelude::*;

/// Catches a class attribute that gains `Final`.
/// Old: `class C: a: int = 1`; new: `class C: a: Final[int] = 1`.
/// Type checkers reject every subclass that overrides the attribute.
/// Exceptions: an attribute already final, and a module-level variable, which is not a class
/// member.
pub struct AttributeFinalAdded;

impl Compare for AttributeFinalAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "ATTRIBUTE_FINAL_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "attribute {symbol} became final",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let py = PyChange::of(change);
        py.pairs()
            .into_iter()
            .filter(|pair| pair.is_attribute() && py.in_class(pair))
            .filter(|pair| !pair.old.has_modifier("final") && pair.new.has_modifier("final"))
            .map(|pair| Hit::named(pair.new).modifier("final"))
            .collect()
    }
}
