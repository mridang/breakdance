//! The attribute of a symbol that the rules compare: its native type and its value.

use crate::languages::php::rules::sym::*;

/// The attribute of a symbol that has no signature: its native type and value. A symbol with
/// neither has no attribute row, so no check compares it.
pub(crate) fn attr(sym: &Sym) -> Option<(String, String)> {
    if sym.signature.is_some() || (sym.ty.is_none() && sym.value.is_none()) {
        return None;
    }
    Some((
        sym.ty.clone().unwrap_or_default(),
        sym.value.clone().unwrap_or_default(),
    ))
}
