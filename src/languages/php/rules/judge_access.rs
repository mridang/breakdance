//! The judges of access: a visibility that was reduced, and a member that changed between static
//! and instance.

use crate::ir::vocab::{Modifier, SymbolKind};
use crate::languages::php::rules::helpers::*;
use crate::languages::php::rules::hit::*;
use crate::languages::php::rules::side::*;
use crate::languages::php::rules::sym::*;

/// A member whose visibility was reduced. Public to anything else is always breaking; protected to
/// private is breaking unless the owning class is final.
pub(crate) fn visibility_reduced(
    qualified: &str,
    kind: SymbolKind,
    old: &Side,
    o: &Sym,
    n: &Sym,
) -> Vec<Hit> {
    if o.kind != Some(kind) || n.kind != Some(kind) {
        return vec![];
    }
    let (Some(ro), Some(rn)) = (rank(o.visibility), rank(n.visibility)) else {
        return vec![];
    };
    if rn >= ro {
        return vec![];
    }
    let new_word = n.visibility.map_or("", |v| v.as_str());
    if ro == 2 {
        vec![hit(qualified, format!("public -> {new_word}"))]
    } else if rn == 0 && !owner_is_final(old, o) {
        vec![hit(qualified, "protected -> private")]
    } else {
        vec![]
    }
}

/// A member that became static or became an instance member.
pub(crate) fn scope_changed(qualified: &str, kind: SymbolKind, o: &Sym, n: &Sym) -> Vec<Hit> {
    if o.kind != Some(kind) || n.kind != Some(kind) {
        return vec![];
    }
    let was = o.modifiers.contains(&Modifier::Static);
    let is = n.modifiers.contains(&Modifier::Static);
    match (was, is) {
        (true, false) => vec![hit(qualified, "static -> instance")],
        (false, true) => vec![hit(qualified, "instance -> static")],
        _ => vec![],
    }
}
