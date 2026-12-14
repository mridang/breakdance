//! The METHOD_NOW_ABSTRACT breakage rule, one of the Java rules over the IR.

use super::prelude::*;

/// Catches a public or protected method of a public class that gains the abstract modifier.
/// Example: `public void run() {}` becomes `public abstract void run();`.
/// It breaks users because a subclass that does not implement the method, or a call on an
/// instance that never overrode it, fails at run time with `AbstractMethodError`.
/// Exceptions: methods that were already abstract, and members of a non-public container.
pub struct MethodNowAbstract;

impl Compare for MethodNowAbstract {
    const SPEC: RuleSpec = RuleSpec {
        id: "METHOD_NOW_ABSTRACT",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "{kind} {symbol} became abstract",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.changed_members(
            &[SymbolKind::Method],
            |pair| pair.gained_modifier("abstract"),
            |hit, _| hit.modifier("abstract"),
        )
    }
}
