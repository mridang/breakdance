//! The TYPE_NESTED_REMOVED breakage rule, one of the Java rules over the IR.

use super::prelude::*;

/// Catches a public or protected type nested in a public class that the new side no longer has.
/// Example: `public static class Inner {}` inside `Outer` is deleted.
/// It breaks users because references to `Outer.Inner` stop compiling.
/// Exceptions: nested types of a non-public container, and private nested types.
pub struct TypeNestedRemoved;

impl Compare for TypeNestedRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "TYPE_NESTED_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::DeclarationRemoved],
        message: "public {kind} {symbol} was removed",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.removed_declared(|member| member.is_type() && member.is_exposed())
    }
}
