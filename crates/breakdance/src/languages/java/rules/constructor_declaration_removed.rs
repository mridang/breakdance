//! The CONSTRUCTOR_DECLARATION_REMOVED breakage rule, one of the Java rules over the IR.

use super::prelude::*;

/// Catches a public or protected constructor of a public class that the new side no longer has.
/// Example: `public Shape(int n)` is removed and only `public Shape()` remains.
/// It breaks users because `new Shape(n)` stops compiling.
/// Exceptions: a constructor that is still present with the same parameters, and private
/// constructors.
pub struct ConstructorDeclarationRemoved;

impl Compare for ConstructorDeclarationRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "CONSTRUCTOR_DECLARATION_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::DeclarationRemoved],
        message: "public {kind} {symbol} was removed",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.removed_declared(|member| {
            member.is_kind(SymbolKind::Constructor) && member.is_exposed()
        })
    }
}
