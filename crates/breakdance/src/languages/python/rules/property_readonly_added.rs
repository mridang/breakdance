//! PROPERTY_READONLY_ADDED: a property loses its setter, or a field becomes read-only, so it cannot
//! be assigned.

use super::prelude::*;
use crate::ir::vocab::SymbolKind;

/// Catches a property that becomes read-only: its setter is removed, so assigning to it raises an
/// error. It also catches an attribute that becomes read-only, such as a field of a dataclass that
/// now sets `frozen=True`.
/// Old: `@property` with `@x.setter`; new: `@property` alone. Old: `a: int` in a dataclass; new:
/// the same dataclass with `frozen=True`.
/// Exceptions: a property or attribute that was already read-only.
pub struct PropertyReadonlyAdded;

impl Compare for PropertyReadonlyAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "PROPERTY_READONLY_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "{kind} {symbol} became read-only",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PyChange::of(change)
            .pairs()
            .into_iter()
            .filter(|pair| {
                (pair.is_function() && pair.old.is_kind(SymbolKind::Property))
                    || pair.is_attribute()
            })
            .filter(|pair| !pair.old.has_modifier("readonly") && pair.new.has_modifier("readonly"))
            .map(|pair| Hit::named(pair.new).modifier("read-only"))
            .collect()
    }
}
