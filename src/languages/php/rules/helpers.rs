//! Helpers shared by the judges: the visibility rank, the type label and the final-owner test.

use crate::ir::vocab::{Modifier, Visibility};
use crate::languages::php::rules::side::*;
use crate::languages::php::rules::sym::*;

/// Rank of a visibility for reduction checks. Only the three PHP levels have one.
pub(crate) fn rank(visibility: Option<Visibility>) -> Option<u8> {
    match visibility {
        Some(Visibility::Public) => Some(2),
        Some(Visibility::Protected) => Some(1),
        Some(Visibility::Private) => Some(0),
        _ => None,
    }
}

/// A type text as a message shows it, or `no type` when the text is empty.
pub(crate) fn type_label(text: &str) -> &str {
    if text.is_empty() { "no type" } else { text }
}

/// True when the class that contains `sym` is final in the old snapshot. A protected member of a
/// final class is not reachable from outside, so its reduction to private is not breaking.
pub(crate) fn owner_is_final(old: &Side, sym: &Sym) -> bool {
    sym.parent
        .as_deref()
        .and_then(|p| old.get(p))
        .is_some_and(|owner| owner.modifiers.contains(&Modifier::Final))
}
