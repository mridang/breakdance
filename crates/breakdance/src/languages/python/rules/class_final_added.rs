//! CLASS_FINAL_ADDED: a class gains `@final`.

use super::prelude::*;

/// Catches a class that gains `@typing.final`.
/// Old: `class C`; new: `@final class C`.
/// Type checkers reject every subclass of the class.
/// Exceptions: a class already final.
pub struct ClassFinalAdded;

impl Compare for ClassFinalAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "CLASS_FINAL_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "class {symbol} became final",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PyChange::of(change)
            .pairs()
            .into_iter()
            .filter(|pair| pair.is_class())
            .filter(|pair| !pair.old.has_modifier("final") && pair.new.has_modifier("final"))
            .map(|pair| Hit::named(pair.new).modifier("final"))
            .collect()
    }
}
