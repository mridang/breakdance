//! The METHOD_STATIC_ADDED breakage rule, one of the Java rules over the IR.

use super::prelude::*;

/// Catches a public or protected method of a public class that gains the static modifier.
/// Example: `public void run()` becomes `public static void run()`.
/// It breaks users because instance calls such as `obj.run()` stop compiling.
/// Exceptions: methods that were already static, and members of a non-public container.
pub struct MethodStaticAdded;

impl Compare for MethodStaticAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "METHOD_STATIC_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "{kind} {symbol} became static",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.changed_members(
            &[SymbolKind::Method],
            |pair| pair.gained_modifier("static"),
            |hit, _| hit.modifier("static"),
        )
    }
}
