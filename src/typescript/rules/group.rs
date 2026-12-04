//! The consumer-facing group of a TypeScript symbol kind, the same table the removed Cozo rules
//! used.

use crate::ir::schema::SymbolRow;
use crate::ir::vocab::SymbolKind;

/// The consumer-facing group of a symbol kind. A change of group is a change of what the name is.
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
}

/// The group of a row's kind. TypeDoc's `other` kind files under namespace; kinds with no group
/// (events, macros, ...) give `None`.
pub(crate) fn group_of(row: &SymbolRow) -> Option<Group> {
    Some(match row.kind {
        Some(SymbolKind::Package) => Group::Namespace,
        Some(SymbolKind::Class) => Group::Class,
        Some(SymbolKind::Interface) => Group::Interface,
        Some(SymbolKind::Enum) => Group::Enum,
        Some(SymbolKind::EnumMember) => Group::EnumCase,
        Some(SymbolKind::TypeAlias) => Group::TypeAlias,
        Some(SymbolKind::Function | SymbolKind::Method | SymbolKind::Constructor) => {
            Group::Callable
        }
        Some(SymbolKind::Property | SymbolKind::Field) => Group::Property,
        Some(SymbolKind::Variable | SymbolKind::Constant) => Group::Value,
        None if row.source_kind == "other" => Group::Namespace,
        _ => return None,
    })
}

#[cfg(test)]
#[path = "group.test.rs"]
mod tests;
