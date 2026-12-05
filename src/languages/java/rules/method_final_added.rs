//! The METHOD_FINAL_ADDED breakage rule, one of the Java rules over the IR.

use super::prelude::*;

/// Catches a public or protected method of a public class, declared or inherited, that becomes
/// final.
/// Example: `public void run()` becomes `public final void run()`.
/// It breaks users because every subclass that overrides the method stops compiling.
/// Exceptions: methods that were already final, static methods (they are not overridden, so
/// `final` does not change what a subclass can do), and private or package-private methods.
pub struct MethodFinalAdded;

impl Compare for MethodFinalAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "METHOD_FINAL_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        message: "public or protected method in {symbol} became final",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let found = change.old().public_symbols().flat_map(|container| {
            let name = container.qualified();
            let after = change.new().members(name).into_iter();
            let finals: HashSet<&str> = after
                .filter(|now| {
                    now.is_kind(SymbolKind::Method)
                        && now.has_modifier("final")
                        && !now.has_modifier("static")
                })
                .map(Member::signature)
                .collect();
            let before = change.old().members(name).into_iter().filter(|before| {
                before.is_kind(SymbolKind::Method)
                    && before.is_exposed()
                    && !before.has_modifier("final")
                    && !before.has_modifier("static")
                    && finals.contains(before.signature())
            });
            let reported = before.map(|before| match before.parent() == Some(name) {
                true => before,
                false => container,
            });
            reported.collect::<Vec<_>>()
        });
        change.report(found.collect())
    }
}
