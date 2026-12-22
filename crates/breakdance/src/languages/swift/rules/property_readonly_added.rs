//! The read-only rule: a public variable becomes a constant, or loses its setter, so assignments to
//! it stop compiling.

use super::prelude::*;
use crate::ir::rules::core::symbol::Symbol;

/// PROPERTY_READONLY_ADDED catches a public `var` that becomes `let`, or whose setter is removed.
///
/// Old: `public var count: Int`. New: `public let count: Int`. An assignment such as `obj.count =
/// 1` stops compiling. Old: `var count: Int { get set }`. New: `var count: Int { get }`. The same
/// assignment stops compiling.
///
/// It breaks users because the property can no longer be written to. Exceptions: a property that
/// was already read-only (a `let`, or an accessor block with a getter and no setter) is not
/// reported, and a `var` that stays writable is not reported.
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
            let is_variable =
                |s: &Symbol| s.is_kind(SymbolKind::Property) || s.is_kind(SymbolKind::Variable);
            let writable =
                |s: &Symbol| is_variable(s) && !s.has_modifier("let") && !s.is_get_only();
            let became_constant = is_variable(pair.old)
                && (pair.new.is_kind(SymbolKind::Property)
                    || pair.new.is_kind(SymbolKind::Constant))
                && pair.gained_modifier("let");
            let lost_setter = writable(pair.old) && is_variable(pair.new) && pair.new.is_get_only();
            (became_constant || lost_setter).then(|| Hit::at(pair.new).modifier("read-only"))
        })
    }
}
