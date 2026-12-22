//! The METHOD_FINAL_ADDED breakage rule, one of the Java rules over the IR.

use super::prelude::*;

/// Catches a public or protected method of a public class, declared or inherited, that becomes
/// final.
/// Example: `public void run()` becomes `public final void run()`.
/// It breaks users because every subclass that overrides the method stops compiling. A static
/// method is hidden rather than overridden, and a subclass that declares a static method with the
/// same signature stops compiling too, because it would hide a final method.
/// Exceptions: methods that were already final, private or package-private methods, and the
/// methods of a class that was already final, which nothing could override.
pub struct MethodFinalAdded;

impl Compare for MethodFinalAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "METHOD_FINAL_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "public or protected method in {symbol} became final",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let mut reported = HashSet::new();
        change
            .base()
            .public_symbols()
            .filter(|container| !container.has_modifier("final"))
            .flat_map(|container| {
                let name = container.qualified();
                let after = change.head().members(name).into_iter();
                let finals: HashSet<&str> = after
                    .filter(|now| now.is_kind(SymbolKind::Method) && now.has_modifier("final"))
                    .map(Member::signature)
                    .collect();
                let before = change.base().members(name).into_iter().filter(|before| {
                    before.is_kind(SymbolKind::Method)
                        && before.is_exposed()
                        && !before.has_modifier("final")
                        && finals.contains(before.signature())
                });
                before
                    .map(|before| match before.parent() == Some(name) {
                        true => (before, Hit::at(before)),
                        false => (container, Hit::at(container).member(before)),
                    })
                    .collect::<Vec<_>>()
            })
            .filter(|(at, _)| reported.insert(at.qualified().to_string()))
            .map(|(_, hit)| hit.modifier("final"))
            .collect()
    }
}
