//! One symbol of one side of a snapshot pair, with the questions the Java rules ask of it.

use crate::ir::vocab::{Modifier, SymbolKind, Visibility};
use std::collections::HashSet;

/// One symbol of one side, keyed by its qualified name.
#[derive(Debug, Clone)]
pub(crate) struct Sym {
    /// The qualified name, which is the symbol's id on its side.
    pub qualified: String,
    /// The simple name, as written in the source.
    pub name: String,
    /// The IR kind, or `None` when the IR does not map the source kind.
    pub kind: Option<SymbolKind>,
    /// The kind as the source language writes it, used for the message when `kind` is `None`.
    pub source_kind: String,
    /// The declared access level.
    pub visibility: Option<Visibility>,
    /// Qualified name of the containing symbol; `None` for a top-level symbol.
    pub parent: Option<String>,
    /// The modifiers the symbol carries.
    pub modifiers: HashSet<Modifier>,
    /// Canonical text of each supertype, in source order.
    pub supers: Vec<String>,
    /// The written type of a field or constant, as the IR keeps it.
    pub type_text: Option<String>,
    /// The written result type of a method; `None` for a symbol with no signature.
    pub returns: Option<String>,
    /// The constant value of a constant, or the annotation default of an element.
    pub value: Option<String>,
    /// The source file the symbol is declared in.
    pub file: Option<String>,
    /// The line the symbol is declared on.
    pub line: Option<i64>,
}

impl Sym {
    /// Whether the symbol has the given IR kind.
    pub(crate) fn is_kind(&self, kind: SymbolKind) -> bool {
        self.kind == Some(kind)
    }

    /// Whether the symbol is a class, interface, enum or annotation type.
    pub(crate) fn is_type(&self) -> bool {
        matches!(
            self.kind,
            Some(
                SymbolKind::Class
                    | SymbolKind::Interface
                    | SymbolKind::Enum
                    | SymbolKind::Attribute
            )
        )
    }

    /// Whether the symbol carries the given modifier.
    pub(crate) fn has_modifier(&self, modifier: Modifier) -> bool {
        self.modifiers.contains(&modifier)
    }

    /// Whether the symbol is declared public.
    pub(crate) fn is_public(&self) -> bool {
        self.visibility == Some(Visibility::Public)
    }

    /// Whether the symbol is declared private.
    pub(crate) fn is_private(&self) -> bool {
        self.visibility == Some(Visibility::Private)
    }

    /// Whether the symbol is public or protected, the access that reaches subclasses and callers.
    pub(crate) fn is_public_or_protected(&self) -> bool {
        matches!(self.access_rank(), Some(2 | 3))
    }

    /// Access rank: public is 3, protected 2, package 1 and private 0. `None` without a level.
    pub(crate) fn access_rank(&self) -> Option<u8> {
        match self.visibility? {
            Visibility::Public => Some(3),
            Visibility::Protected => Some(2),
            Visibility::Internal => Some(1),
            Visibility::Private => Some(0),
        }
    }

    /// Whether this symbol narrows to `now`: it is public or protected here and `now` is less
    /// accessible.
    pub(crate) fn narrows_to(&self, now: &Sym) -> bool {
        match (self.access_rank(), now.access_rank()) {
            (Some(before), Some(after)) => before >= 2 && after < before,
            _ => false,
        }
    }

    /// Whether the symbol is declared directly inside the container with this qualified name.
    pub(crate) fn is_declared_by(&self, container: &str) -> bool {
        self.parent.as_deref() == Some(container)
    }

    /// The part of the qualified name after its first `#`, or the whole name when it has none.
    pub(crate) fn signature(&self) -> &str {
        match self.qualified.find('#') {
            Some(at) => &self.qualified[at + 1..],
            None => &self.qualified,
        }
    }
}
