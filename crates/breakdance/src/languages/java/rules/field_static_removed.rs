//! The FIELD_STATIC_REMOVED breakage rule, one of the Java rules over the IR.

use super::prelude::*;

/// Catches a public or protected static field of a public class that becomes an instance field.
/// Example: `public static int count;` becomes `public int count;`.
/// It breaks users because reads through the type, such as `Type.count`, stop compiling.
/// Exceptions: fields that stay static, and fields of a non-public container.
pub struct FieldStaticRemoved;

impl Compare for FieldStaticRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "FIELD_STATIC_REMOVED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierRemoved],
        message: "{kind} {symbol} stopped being static",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.changed_members(
            &[SymbolKind::Field],
            |pair| pair.lost_modifier("static"),
            |hit, _| hit.modifier("static"),
        )
    }
}
