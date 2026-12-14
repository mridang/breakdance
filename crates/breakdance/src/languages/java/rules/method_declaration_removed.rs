//! The METHOD_DECLARATION_REMOVED breakage rule, one of the Java rules over the IR.

use super::prelude::*;

/// Catches a public or protected method declared by a public class that the new side no longer has,
/// including one whose parameter list changed.
/// Example: `public void run(int n)` becomes `public void run()`.
/// It breaks users because every call to the method stops compiling.
/// Exceptions: methods the class still inherits (see METHOD_REMOVED_IN_SUPERCLASS), and private
/// methods.
pub struct MethodDeclarationRemoved;

impl Compare for MethodDeclarationRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "METHOD_DECLARATION_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::DeclarationRemoved],
        message: "public {kind} {symbol} was removed",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.removed_declared(|member| member.is_kind(SymbolKind::Method) && member.is_exposed())
    }
}
