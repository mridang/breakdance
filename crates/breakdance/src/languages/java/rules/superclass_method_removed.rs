//! The SUPERCLASS_METHOD_REMOVED breakage rule, one of the Java rules over the IR.

use super::prelude::*;

/// Catches a public class that no longer inherits a public or protected method from a superclass.
/// Example: `class Child extends Base` loses `public void run()` when `Base` drops it.
/// It breaks users because calls to the inherited method through the child stop compiling.
/// Exceptions: a method the class declares itself, and a method its superclass still has.
pub struct SuperclassMethodRemoved;

impl Compare for SuperclassMethodRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "SUPERCLASS_METHOD_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::MemberUninherited],
        message: "{kind} {symbol} no longer inherits a public or protected method",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.removed_inherited(|member| member.is_kind(SymbolKind::Method) && member.is_exposed())
    }
}
