//! Tests and helpers the Java breakage rules share: type kinds, access, and the modifier changes.

use super::facts::{Side, Sym, rank};
use crate::ir::vocab::{Modifier, SymbolKind};

/// Whether the IR kind is one of the four type declarations.
pub(crate) fn is_type(kind: Option<SymbolKind>) -> bool {
    matches!(
        kind,
        Some(SymbolKind::Class | SymbolKind::Interface | SymbolKind::Enum | SymbolKind::Attribute)
    )
}

/// Symbols that are public, with every container public, on both sides: the old symbol and its
/// new counterpart by qualified name.
pub(crate) fn public_pairs<'a>(
    old: &'a Side,
    new: &'a Side,
) -> impl Iterator<Item = (&'a Sym, &'a Sym)> {
    old.symbols()
        .iter()
        .filter(move |o| old.is_public(&o.qualified) && new.is_public(&o.qualified))
        .filter_map(move |o| new.get(&o.qualified).map(|n| (o, n)))
}

/// Access is public or protected.
pub(crate) fn public_or_protected(sym: &Sym) -> bool {
    matches!(rank(sym.visibility), Some(2 | 3))
}

/// Whether the container that declares `sym` is public, so the member is API.
pub(crate) fn in_public_container(side: &Side, sym: &Sym) -> bool {
    sym.parent.as_deref().is_some_and(|p| side.is_public(p))
}

pub(crate) fn gains(old: &Side, new: &Side, kind: SymbolKind, modifier: Modifier) -> Vec<String> {
    public_pairs(old, new)
        .filter(|(o, n)| {
            o.kind == Some(kind)
                && n.kind == Some(kind)
                && !o.modifiers.contains(&modifier)
                && n.modifiers.contains(&modifier)
        })
        .map(|(o, _)| o.qualified.clone())
        .collect()
}

/// A public or protected member of a public container, of `kind`, gains (`gained`) or loses a
/// modifier. The member keeps its id, so the change shows on the same symbol.
pub(crate) fn modifier_changed(
    old: &Side,
    new: &Side,
    kind: SymbolKind,
    modifier: Modifier,
    gained: bool,
) -> Vec<String> {
    old.symbols()
        .iter()
        .filter(|o| o.kind == Some(kind) && public_or_protected(o) && in_public_container(old, o))
        .filter(|o| {
            new.get(&o.qualified).is_some_and(|n| {
                let had = o.modifiers.contains(&modifier);
                let has = n.modifiers.contains(&modifier);
                n.kind == Some(kind) && had != has && has == gained
            })
        })
        .map(|o| o.qualified.clone())
        .collect()
}
