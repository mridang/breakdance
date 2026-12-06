//! PROPERTY_READONLY_ADDED: a property loses its setter and becomes read-only.

use super::prelude::*;
use crate::ir::vocab::SymbolKind;

/// Catches a property that becomes read-only: its setter is removed, so assigning to it raises an
/// error.
/// Old: `@property` with `@x.setter`; new: `@property` alone.
/// Exceptions: a property that was already read-only.
pub struct PropertyReadonlyAdded;

impl Compare for PropertyReadonlyAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "PROPERTY_READONLY_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        message: "property {symbol} became read-only",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PyChange::of(change)
            .pairs()
            .into_iter()
            .filter(|pair| pair.is_function() && pair.old.is_kind(SymbolKind::Property))
            .filter(|pair| !pair.old.has_modifier("readonly") && pair.new.has_modifier("readonly"))
            .map(|pair| Hit::named(pair.new))
            .collect()
    }
}
