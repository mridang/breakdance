//! The consumer-facing group of a TypeScript symbol kind: a change of group is a change of what
//! the name is.

use crate::ir::rules::core::symbol::Symbol;
use crate::ir::vocab::SymbolKind;

/// The consumer-facing group of a symbol kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Group {
    Namespace,
    Class,
    Interface,
    Enum,
    EnumCase,
    TypeAlias,
    Callable,
    Property,
    Value,
}

impl Group {
    /// The group of each kind that has one.
    const KINDS: [(SymbolKind, Group); 13] = [
        (SymbolKind::Package, Group::Namespace),
        (SymbolKind::Class, Group::Class),
        (SymbolKind::Interface, Group::Interface),
        (SymbolKind::Enum, Group::Enum),
        (SymbolKind::EnumMember, Group::EnumCase),
        (SymbolKind::TypeAlias, Group::TypeAlias),
        (SymbolKind::Function, Group::Callable),
        (SymbolKind::Method, Group::Callable),
        (SymbolKind::Constructor, Group::Callable),
        (SymbolKind::Property, Group::Property),
        (SymbolKind::Field, Group::Property),
        (SymbolKind::Variable, Group::Value),
        (SymbolKind::Constant, Group::Value),
    ];

    /// The group of a symbol's kind. TypeDoc's `other` kind, which has no normalised kind, files
    /// under namespace; kinds with no group (events, macros, ...) give `None`.
    pub(crate) fn of(symbol: &Symbol) -> Option<Group> {
        Self::KINDS
            .iter()
            .find(|(kind, _)| symbol.is_kind(*kind))
            .map(|(_, group)| *group)
            .or_else(|| (symbol.source_kind() == "other").then_some(Group::Namespace))
    }

    /// The group's word as a message shows it.
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Group::Namespace => "namespace",
            Group::Class => "class",
            Group::Interface => "interface",
            Group::Enum => "enum",
            Group::EnumCase => "enum_case",
            Group::TypeAlias => "type_alias",
            Group::Callable => "callable",
            Group::Property => "property",
            Group::Value => "value",
        }
    }

    /// Containers whose members are compared.
    pub(crate) fn is_container(self) -> bool {
        matches!(
            self,
            Group::Namespace | Group::Class | Group::Interface | Group::Enum
        )
    }

    /// Classes and interfaces, the types that can extend or implement a base.
    pub(crate) fn is_class_or_interface(self) -> bool {
        matches!(self, Group::Class | Group::Interface)
    }

    /// Callables and properties: the members a `static` keyword can change.
    pub(crate) fn is_member_group(self) -> bool {
        matches!(self, Group::Callable | Group::Property)
    }
}

#[cfg(test)]
#[path = "group.test.rs"]
mod tests;
