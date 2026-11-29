//! Public containers that gain an abstract method on the new side.

use super::facts::{Side, sig_of};
use crate::ir::vocab::{Modifier, SymbolKind};

/// A public container of `kind` declares an abstract method on the new side that the old side did
/// not have, so every implementer or subclass must now define it. Reported against the container.
pub(crate) fn abstract_method_added(old: &Side, new: &Side, kind: SymbolKind) -> Vec<String> {
    new.symbols()
        .iter()
        .filter(|c| {
            c.kind == Some(kind) && new.is_public(&c.qualified) && old.is_public(&c.qualified)
        })
        .filter(|c| old.get(&c.qualified).is_some_and(|o| o.kind == Some(kind)))
        .filter(|c| kind != SymbolKind::Class || c.modifiers.contains(&Modifier::Abstract))
        .filter(|c| {
            new.own_members(&c.qualified).iter().any(|m| {
                m.kind == Some(SymbolKind::Method)
                    && m.modifiers.contains(&Modifier::Abstract)
                    && !old.has_member(&c.qualified, sig_of(&m.qualified))
            })
        })
        .map(|c| c.qualified.clone())
        .collect()
}
