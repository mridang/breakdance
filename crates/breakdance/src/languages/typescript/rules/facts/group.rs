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
    /// The group of a symbol's kind. TypeDoc's `other` kind, which has no normalised kind, files
    /// under namespace; kinds with no group (events, macros, ...) give `None`.
    pub(crate) fn of(symbol: &Symbol) -> Option<Group> {
        Some(match symbol.kind() {
            Some(SymbolKind::Package) => Group::Namespace,
            Some(SymbolKind::Class) => Group::Class,
            Some(SymbolKind::Interface) => Group::Interface,
            Some(SymbolKind::Enum) => Group::Enum,
            Some(SymbolKind::EnumMember) => Group::EnumCase,
            Some(SymbolKind::Variable | SymbolKind::Constant) if Self::object_literal(symbol) => {
                Group::Namespace
            }
            Some(SymbolKind::TypeAlias) if Self::object_literal(symbol) => Group::Interface,
            Some(SymbolKind::TypeAlias) => Group::TypeAlias,
            Some(SymbolKind::Function | SymbolKind::Method | SymbolKind::Constructor) => {
                Group::Callable
            }
            Some(SymbolKind::Property | SymbolKind::Field) => Group::Property,
            Some(SymbolKind::Variable | SymbolKind::Constant) => Group::Value,
            None if symbol.source_kind() == "other" => Group::Namespace,
            _ => return None,
        })
    }

    /// Whether the symbol's type is an object literal whose members the importer read into child
    /// symbols. Such a value is an object with named members, and such an alias is an interface.
    pub(crate) fn object_literal(symbol: &Symbol) -> bool {
        symbol.shape().attribute("ext.object_literal") == Some("true")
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

    /// Type aliases and object literal aliases, which an alias's type text can move between.
    pub(crate) fn is_alias_like(self) -> bool {
        matches!(self, Group::TypeAlias | Group::Interface)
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
