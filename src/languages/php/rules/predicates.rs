//! Predicates that decide which symbols a check applies to: callables, and callables reachable from
//! outside.

use crate::ir::vocab::{SymbolKind, Visibility};
use crate::languages::php::rules::sym::*;

/// Whether a symbol is a callable: a method, constructor or function.
pub(crate) fn is_callable(sym: &Sym) -> bool {
    matches!(
        sym.kind,
        Some(SymbolKind::Method | SymbolKind::Function | SymbolKind::Constructor)
    )
}

/// Callables that are reachable outside their class: a private one is never checked.
pub(crate) fn not_private(sym: &Sym) -> bool {
    sym.visibility != Some(Visibility::Private)
}
