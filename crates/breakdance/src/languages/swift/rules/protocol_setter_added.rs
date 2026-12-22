//! The protocol setter rule: a property requirement of a public protocol gains a setter.

use super::prelude::*;

/// PROTOCOL_SETTER_ADDED catches a property requirement of a public protocol that was `{ get }` and
/// is now `{ get set }`.
///
/// Old: `protocol Store { var count: Int { get } }`. New: `protocol Store { var count: Int { get
/// set } }`. A type that conforms with a read-only property, such as a computed property or a
/// `let`, no longer satisfies the requirement.
///
/// It breaks users because every conforming type must now make the property writable. Exceptions:
/// a requirement that already had a setter, one that loses its setter (PROPERTY_READONLY_ADDED
/// reports that), and a property of a struct or class, which a setter only makes more capable, are
/// not reported.
pub struct ProtocolSetterAdded;

impl Compare for ProtocolSetterAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "PROTOCOL_SETTER_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::MemberRequirementAdded],
        message: "public {symbol} now requires a setter of every conforming type",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.pair_hits(|pair| {
            let in_protocol = pair
                .new
                .parent()
                .is_some_and(|parent| change.is_kind_on_both(parent, SymbolKind::Protocol));
            let is_property = |s: &crate::ir::rules::core::symbol::Symbol| {
                s.is_kind(SymbolKind::Property) || s.is_kind(SymbolKind::Variable)
            };
            (in_protocol
                && is_property(pair.old)
                && is_property(pair.new)
                && pair.old.is_get_only()
                && !pair.new.is_get_only())
            .then(|| Hit::at(pair.new))
        })
    }
}
