//! What the Java rules ask of one symbol beyond what the shared core answers: whether it is a
//! type, how far it reaches, and its signature.

use crate::ir::rules::core::symbol::Symbol;
use crate::ir::vocab::{SymbolKind, Visibility};

/// The kinds of symbol that are Java types: class, interface, enum and annotation type.
pub(crate) const TYPES: [SymbolKind; 4] = [
    SymbolKind::Class,
    SymbolKind::Interface,
    SymbolKind::Enum,
    SymbolKind::Attribute,
];

/// The kinds of a field: a plain field, or a constant.
pub(crate) const FIELDS: [SymbolKind; 2] = [SymbolKind::Field, SymbolKind::Constant];

/// The Java facts of a symbol.
pub(crate) trait Member {
    /// Whether the symbol is a class, interface, enum or annotation type.
    fn is_type(&self) -> bool;

    /// Whether the symbol is of one of `kinds`.
    fn is_any(&self, kinds: &[SymbolKind]) -> bool;

    /// Whether this symbol and `other` are both of the same one of `kinds`.
    fn shares_kind(&self, other: &Symbol, kinds: &[SymbolKind]) -> bool;

    /// Whether the symbol is public or protected, the access that reaches subclasses and callers.
    fn is_exposed(&self) -> bool;

    /// Access rank: public is 3, protected 2, package 1 and private 0. `None` without a level.
    fn access_rank(&self) -> Option<u8>;

    /// Whether this symbol narrows to `now`: it is public or protected here and `now` is less
    /// accessible.
    fn narrows_to(&self, now: &Symbol) -> bool;

    /// The part of the qualified name after its first `#`, or the whole name when it has none.
    fn signature(&self) -> &str;
}

impl Member for Symbol {
    fn is_type(&self) -> bool {
        self.is_any(&TYPES)
    }

    fn is_any(&self, kinds: &[SymbolKind]) -> bool {
        kinds.iter().any(|&kind| self.is_kind(kind))
    }

    fn shares_kind(&self, other: &Symbol, kinds: &[SymbolKind]) -> bool {
        kinds
            .iter()
            .any(|&kind| self.is_kind(kind) && other.is_kind(kind))
    }

    fn is_exposed(&self) -> bool {
        matches!(self.access_rank(), Some(2 | 3))
    }

    fn access_rank(&self) -> Option<u8> {
        match self.visibility()? {
            Visibility::Public => Some(3),
            Visibility::Protected => Some(2),
            Visibility::Internal => Some(1),
            Visibility::Private => Some(0),
        }
    }

    fn narrows_to(&self, now: &Symbol) -> bool {
        match (self.access_rank(), now.access_rank()) {
            (Some(before), Some(after)) => before >= 2 && after < before,
            _ => false,
        }
    }

    fn signature(&self) -> &str {
        let qualified = self.qualified();
        qualified
            .find('#')
            .map_or(qualified, |at| &qualified[at + 1..])
    }
}
