//! The Dart rule that a public member was added to a type that others can implement.

use super::prelude::*;

/// A public instance member added to an interface that others can implement but cannot extend,
/// meaning it is an `interface` type that is not final, sealed or base. Every implementer must now
/// provide the member, whether or not it has a body, because nothing can inherit it.
///
/// Example: `abstract interface class Store` gains `void clear();`. Every class that implements
/// `Store` stops compiling until it adds `clear`.
///
/// A member added to an abstract class that can also be extended is ABSTRACT_CLASS_MEMBER_ADDED's,
/// because the page lists an abstract member and a concrete one the same way.
pub struct InterfaceMemberAdded;

impl InterfaceMemberAdded {
    /// The kinds of type that others can implement.
    const IMPLEMENTABLE: [SymbolKind; 3] =
        [SymbolKind::Class, SymbolKind::Interface, SymbolKind::Mixin];

    /// The kinds of member that an implementer must provide.
    const MEMBERS: [SymbolKind; 3] = [SymbolKind::Method, SymbolKind::Property, SymbolKind::Field];

    /// Whether the symbol is public and not hidden.
    fn is_visible(symbol: &Symbol) -> bool {
        symbol.visibility() == Some(Visibility::Public) && !symbol.is_internal()
    }

    /// Whether others can implement the type but not extend it: an interface type.
    pub(super) fn is_interface_only(parent: &Symbol) -> bool {
        parent.is_kind(SymbolKind::Interface) || parent.has_modifier("interface")
    }

    /// Whether others can implement the type: a visible abstract class, interface or mixin that
    /// is not final, sealed or base.
    pub(super) fn is_implementable(parent: &Symbol) -> bool {
        let is_abstract = parent.is_kind(SymbolKind::Interface)
            || parent.has_modifier("abstract")
            || parent.has_modifier("interface");
        Self::IMPLEMENTABLE.iter().any(|&kind| parent.is_kind(kind))
            && is_abstract
            && !["final", "sealed", "base"]
                .iter()
                .any(|word| parent.has_modifier(word))
            && Self::is_visible(parent)
    }

    /// Whether the old snapshot declares the parent as a type others could implement. A type the
    /// old snapshot does not declare, or declared as final, has no implementer the member breaks.
    pub(super) fn was_implementable(change: &Change, parent: &Symbol) -> bool {
        change
            .base()
            .get(parent.qualified())
            .is_some_and(Self::is_implementable)
    }

    /// Whether an implementer must provide the member: a visible instance method, property or
    /// field.
    pub(super) fn is_obligation(member: &Symbol) -> bool {
        Self::is_visible(member)
            && !["static", "const"]
                .iter()
                .any(|word| member.has_modifier(word))
            && Self::MEMBERS.iter().any(|&kind| member.is_kind(kind))
    }
}

impl Compare for InterfaceMemberAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "INTERFACE_MEMBER_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::MemberRequirementAdded],
        message: "public {symbol} was added to a type that others can implement",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let new = change.head();
        let added = change.added_by_name().into_iter().filter(|member| {
            new.parent_of(member).is_some_and(|parent| {
                Self::is_implementable(parent)
                    && Self::is_interface_only(parent)
                    && Self::was_implementable(change, parent)
                    && Self::is_obligation(member)
            })
        });
        Hit::distinct(added.map(Hit::at).collect())
    }
}
