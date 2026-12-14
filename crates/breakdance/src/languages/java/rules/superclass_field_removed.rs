//! The SUPERCLASS_FIELD_REMOVED breakage rule, one of the Java rules over the IR.

use super::prelude::*;

/// Catches a public class that no longer inherits a public or protected field from its superclass.
/// Example: `class Child extends Base` loses `public int count` when `Base` drops it.
/// It breaks users because reads of the inherited field through the child stop compiling.
/// Exceptions: a field the class declares itself, and a field its superclass still has.
pub struct SuperclassFieldRemoved;

impl Compare for SuperclassFieldRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "SUPERCLASS_FIELD_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::MemberUninherited],
        message: "{kind} {symbol} no longer inherits a public or protected field",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.removed_inherited(|member| member.is_any(&FIELDS) && member.is_exposed())
    }
}
