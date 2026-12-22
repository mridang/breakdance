//! The CLASS_VISIBILITY_NARROWED breakage rule, one of the Java rules over the IR.

use super::prelude::*;

/// Catches a public or protected type, with public containers, that narrows to a lower access
/// level.
/// Example: `public class Shape {}` becomes `class Shape {}`, which is package-private.
/// It breaks users because code outside the package that names the type no longer compiles.
/// Exceptions: types inside a non-public container, and types that were already package-private or
/// private.
pub struct ClassVisibilityNarrowed;

impl Compare for ClassVisibilityNarrowed {
    const SPEC: RuleSpec = RuleSpec {
        id: "CLASS_VISIBILITY_NARROWED",
        severity: Severity::Breaking,
        category: Category::Narrowed,
        codes: &[Code::AccessReduced],
        message: "{kind} {symbol} became less accessible",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let old = change.base().public_symbols().filter(|old| old.is_type());
        let found = old.filter_map(|old| {
            let new = change.head().get(old.qualified())?;
            old.narrows_to(new).then_some(SymbolPair { old, new })
        });
        fill_pairs(found.collect(), |hit, pair| {
            hit.change(
                pair.old.visibility_text().unwrap_or("(none)"),
                pair.new.visibility_text().unwrap_or("(none)"),
            )
        })
    }
}
