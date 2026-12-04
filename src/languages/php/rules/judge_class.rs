//! The judges of class-like symbols: removed ancestors, a changed kind, an added modifier and a
//! symbol that became internal.

use crate::ir::vocab::{Modifier, SymbolKind};
use crate::languages::php::rules::check::*;
use crate::languages::php::rules::hit::*;
use crate::languages::php::rules::side::*;
use crate::languages::php::rules::sym::*;

/// Every ancestor the old snapshot gave a class-like symbol that the new one no longer gives it.
pub(crate) fn ancestor_removed(qualified: &str, old: &Side, new: &Side, o: &Sym) -> Vec<Hit> {
    if !matches!(
        o.kind,
        Some(SymbolKind::Class | SymbolKind::Interface | SymbolKind::Trait)
    ) {
        return vec![];
    }
    old.ancestors(qualified)
        .difference(&new.ancestors(qualified))
        .map(|gone| hit(qualified, gone.clone()))
        .collect()
}

/// The symbol changed from one kind to another, which is reported as the new kind.
pub(crate) fn kind_changed(
    qualified: &str,
    from: SymbolKind,
    to: SymbolKind,
    o: &Sym,
    n: &Sym,
) -> Vec<Hit> {
    if o.kind == Some(from) && n.kind == Some(to) {
        vec![hit(qualified, to.as_str().to_ascii_lowercase())]
    } else {
        vec![]
    }
}

/// A modifier that the new symbol gained and the old one did not have, on a symbol of one kind.
pub(crate) fn modifier_added(
    qualified: &str,
    kind: SymbolKind,
    modifier: Modifier,
    o: &Sym,
    n: &Sym,
) -> Vec<Hit> {
    if o.kind == Some(kind)
        && n.kind == Some(kind)
        && !o.modifiers.contains(&modifier)
        && n.modifiers.contains(&modifier)
    {
        vec![hit(qualified, modifier.as_str())]
    } else {
        vec![]
    }
}

/// A symbol of the grouped kinds that the new snapshot marks `@internal` and the old one did not.
pub(crate) fn became_internal(qualified: &str, group: Group, o: &Sym, n: &Sym) -> Vec<Hit> {
    let applies = match group {
        Group::ClassLike => matches!(
            o.kind,
            Some(SymbolKind::Class | SymbolKind::Interface | SymbolKind::Trait)
        ),
        Group::Property => {
            o.kind == Some(SymbolKind::Property) && n.kind == Some(SymbolKind::Property)
        }
        Group::Function => {
            o.kind == Some(SymbolKind::Function) && n.kind == Some(SymbolKind::Function)
        }
    };
    if applies && !o.internal && n.internal {
        vec![hit(qualified, "@internal")]
    } else {
        vec![]
    }
}
