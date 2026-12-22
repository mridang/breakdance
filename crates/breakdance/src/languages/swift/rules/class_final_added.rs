//! The finality rules: a public class or member gains `final`, so it can no longer be subclassed or
//! overridden.

use super::prelude::*;

/// CLASS_FINAL_ADDED catches a public class that gains `final`.
///
/// Old: `class Base`. New: `final class Base`. A subclass of `Base` in another module stops
/// compiling.
///
/// It breaks users because every subclass of the class is now rejected. DocC prints a class as
/// `class` whether it is `open` or only `public`, so every class that gains `final` is reported.
/// Exceptions: a class that was already `final`, or that gains another modifier only, is not
/// reported.
pub struct ClassFinalAdded;

impl Compare for ClassFinalAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "CLASS_FINAL_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "public {symbol} became final",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.changed(|pair| {
            (pair.new.is_kind(SymbolKind::Class) && pair.gained_modifier("final"))
                .then(|| Hit::at(pair.new).modifier("final"))
        })
    }
}
