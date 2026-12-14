//! The FIELD_FINAL_ADDED breakage rule, one of the Java rules over the IR.

use super::prelude::*;

/// Catches a public or protected field of a public class that becomes final.
/// Example: `public int count;` becomes `public final int count;`.
/// It breaks users because assignments to the field outside its initialiser stop compiling.
/// Exceptions: fields that were already final, and fields of a non-public container.
pub struct FieldFinalAdded;

impl Compare for FieldFinalAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "FIELD_FINAL_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "{kind} {symbol} became final",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.changed_members(
            &[SymbolKind::Field],
            |pair| pair.gained_modifier("final"),
            |hit, _| hit.modifier("final"),
        )
    }
}
