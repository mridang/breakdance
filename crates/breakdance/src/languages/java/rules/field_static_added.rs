//! The FIELD_STATIC_ADDED breakage rule, one of the Java rules over the IR.

use super::prelude::*;

/// Catches a public or protected field of a public class that gains the static modifier.
/// Example: `public int count;` becomes `public static int count;`.
/// It breaks users because instance reads such as `obj.count` stop compiling.
/// Exceptions: fields that were already static, and fields of a non-public container.
pub struct FieldStaticAdded;

impl Compare for FieldStaticAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "FIELD_STATIC_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "{kind} {symbol} became static",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.changed_members(
            &[SymbolKind::Field],
            |pair| pair.gained_modifier("static"),
            |hit, _| hit.modifier("static"),
        )
    }
}
