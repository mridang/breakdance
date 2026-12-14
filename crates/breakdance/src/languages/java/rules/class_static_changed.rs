//! The CLASS_STATIC_CHANGED breakage rule, one of the Java rules over the IR.

use super::prelude::*;

/// Catches a public nested class of a public class that gains or loses the static modifier.
/// Example: `public class Inner {}` becomes `public static class Inner {}`.
/// It breaks users because an inner class needs an enclosing instance (`outer.new Inner()`) and a
/// static nested class must not be created that way, so code that creates the class stops
/// compiling.
/// Exceptions: nested classes that keep the modifier, and top-level classes, which cannot be
/// static.
pub struct ClassStaticChanged;

impl Compare for ClassStaticChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "CLASS_STATIC_CHANGED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded, Code::ModifierRemoved],
        message: "{kind} {symbol} changed its static modifier",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.changed_types(
            SymbolKind::Class,
            |pair| pair.toggled_modifier("static"),
            |hit, pair| {
                let code = match pair.gained_modifier("static") {
                    true => Code::ModifierAdded,
                    false => Code::ModifierRemoved,
                };
                hit.code(code).modifier("static")
            },
        )
    }
}
