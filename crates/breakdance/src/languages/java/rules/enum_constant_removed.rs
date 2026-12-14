//! The ENUM_CONSTANT_REMOVED breakage rule, one of the Java rules over the IR.

use super::prelude::*;

/// Catches an enum constant of a public enum, whatever its access, that the new side no longer has.
/// Example: `enum Color { RED, GREEN }` becomes `enum Color { RED }`.
/// It breaks users because references to `Color.GREEN` stop compiling and switches lose a case.
/// Exceptions: constants of an enum that is itself removed, which
/// OBJECT_DECLARATION_REMOVED reports.
pub struct EnumConstantRemoved;

impl Compare for EnumConstantRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "ENUM_CONSTANT_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::DeclarationRemoved],
        message: "{kind} {symbol} was removed",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.removed_declared(|member| member.is_kind(SymbolKind::EnumMember))
    }
}
