//! Rules for classes that become abstract or final.

use super::facts::Facts;
use super::hit::{Hit, at_new};
use crate::ir::vocab::SymbolKind;

/// A class becomes abstract, so `ClassName()` stops compiling for code that constructs it.
pub(super) fn class_became_abstract(f: &Facts) -> Vec<Hit> {
    f.both()
        .into_iter()
        .filter(|q| {
            f.new.syms[*q].kind == Some(SymbolKind::Class)
                && f.new.has_mod(q, "abstract")
                && !f.old.has_mod(q, "abstract")
        })
        .map(|q| at_new(f, q, "abstract"))
        .collect()
}

/// A public class gains `final`, so code outside its library can no longer extend or implement it.
pub(super) fn class_became_final(f: &Facts) -> Vec<Hit> {
    f.both()
        .into_iter()
        .filter(|q| {
            f.new.syms[*q].kind == Some(SymbolKind::Class)
                && f.new.has_mod(q, "final")
                && !f.old.has_mod(q, "final")
        })
        .map(|q| at_new(f, q, "final"))
        .collect()
}
