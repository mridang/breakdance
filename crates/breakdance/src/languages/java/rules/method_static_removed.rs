//! The METHOD_STATIC_REMOVED breakage rule, one of the Java rules over the IR.

use super::prelude::*;

/// Catches a public or protected static method of a public class that becomes an instance method.
/// Example: `public static int size()` becomes `public int size()`.
/// It breaks users because calls such as `Type.size()` stop compiling.
/// Exceptions: methods that stay static, and members of a non-public container.
pub struct MethodStaticRemoved;

impl Compare for MethodStaticRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "METHOD_STATIC_REMOVED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierRemoved],
        message: "{kind} {symbol} stopped being static",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.changed_members(
            &[SymbolKind::Method],
            |pair| pair.lost_modifier("static"),
            |hit, _| hit.modifier("static"),
        )
    }
}
