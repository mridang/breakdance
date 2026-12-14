//! The read-only rule: a public variable becomes a constant, so assignments to it stop compiling.

use super::prelude::*;

/// PROPERTY_READONLY_ADDED catches a public `var` that becomes `let`.
///
/// Old: `public var count: Int`. New: `public let count: Int`. An assignment such as `obj.count =
/// 1` stops compiling.
///
/// It breaks users because the property can no longer be written to. Exceptions: the change is
/// detected by the gain of `let` on a property or variable, so a `var` that stays `var` is not
/// reported.
pub struct PropertyReadonlyAdded;

impl Compare for PropertyReadonlyAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "PROPERTY_READONLY_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "public {symbol} became read-only",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.changed(|pair| {
            ((pair.old.is_kind(SymbolKind::Property) || pair.old.is_kind(SymbolKind::Variable))
                && (pair.new.is_kind(SymbolKind::Property)
                    || pair.new.is_kind(SymbolKind::Constant))
                && pair.gained_modifier("let"))
            .then(|| Hit::at(pair.new).modifier("read-only"))
        })
    }
}
