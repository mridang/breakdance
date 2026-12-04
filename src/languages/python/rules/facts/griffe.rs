//! Griffe's kinds of object, the kinds its diff compares members by.

use crate::ir::vocab::SymbolKind;

/// A Griffe kind of object. Griffe's diff compares a pair of members only when both have one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Griffe {
    /// A package or a module.
    Module,
    /// A class, protocol, enum, mixin, struct, interface, trait or union.
    Class,
    /// A function, method, constructor or property.
    Function,
    /// A variable, field or constant.
    Attribute,
    /// A type alias.
    TypeAlias,
}

impl Griffe {
    /// The Griffe kind a symbol kind is compared as. `None` for a kind Griffe's diff does not
    /// compare, so such a symbol never forms a pair.
    pub fn of(kind: Option<SymbolKind>) -> Option<Griffe> {
        use SymbolKind as K;
        Some(match kind? {
            K::Package => Griffe::Module,
            K::Class
            | K::Protocol
            | K::Enum
            | K::Mixin
            | K::Struct
            | K::Interface
            | K::Trait
            | K::Union => Griffe::Class,
            K::Function | K::Method | K::Constructor | K::Property => Griffe::Function,
            K::Variable | K::Field | K::Constant => Griffe::Attribute,
            K::TypeAlias => Griffe::TypeAlias,
            _ => return None,
        })
    }

    /// Whether Griffe's diff recurses into this kind: modules and classes.
    pub fn is_container(self) -> bool {
        matches!(self, Griffe::Module | Griffe::Class)
    }

    /// The word Griffe uses for this kind in its messages.
    pub fn as_str(self) -> &'static str {
        match self {
            Griffe::Module => "module",
            Griffe::Class => "class",
            Griffe::Function => "function",
            Griffe::Attribute => "attribute",
            Griffe::TypeAlias => "type_alias",
        }
    }
}
