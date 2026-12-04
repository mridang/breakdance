//! Converts between rustdoc symbols and the shared entries the dialect returns.

use super::*;
use crate::base::html::Entry;
use crate::model::Symbol;

/// The page's entry: the page's own symbol with the symbols it contains as members. A module page
/// holds its re-exports as members and reads them before itself.
pub(crate) fn entry_of(head: &Page, mut acc: Acc) -> Entry<RustSig> {
    let kind = ITEM_KINDS
        .iter()
        .chain(&["mod"])
        .find(|k| **k == head.kind)
        .copied()
        .unwrap_or("other");
    let mut symbols = std::mem::take(&mut acc.symbols);
    let own = if kind == "mod" {
        symbols.pop()
    } else if symbols.is_empty() {
        None
    } else {
        Some(symbols.remove(0))
    };
    let mut top = match own {
        Some(s) => member(kind, s),
        None => {
            let path = format!("{}::{}", head.module, head.name);
            Entry::new(kind, path, vec![], RustSig::default())
        }
    };
    top.sig.unresolved = acc.unresolved;
    top.sig.reexports = acc.reexports;
    top.sig.version = head.version.clone();
    top.sig.crate_root = kind == "mod" && !head.module.contains("::");
    top.members = symbols.into_iter().map(|s| member("member", s)).collect();
    top
}

fn member(kind: &'static str, mut s: Symbol) -> Entry<RustSig> {
    let labels = std::mem::take(&mut s.modifiers);
    let mut e = Entry::new(kind, s.id.clone(), labels, RustSig::default());
    e.name = s.name.clone();
    e.docs = s.docs.take();
    e.sig.symbol = Some(s);
    e
}

/// The symbols of an entry in the order the page read them.
pub(crate) fn symbols_of(mut e: Entry<RustSig>) -> Vec<Symbol> {
    let members = std::mem::take(&mut e.members);
    let own = e.sig.symbol.take().map(|mut s| {
        s.modifiers = e.labels;
        s.docs = e.docs;
        s
    });
    let rest = members.into_iter().flat_map(symbols_of);
    if e.kind == "mod" {
        rest.chain(own).collect()
    } else {
        own.into_iter().chain(rest).collect()
    }
}

#[cfg(test)]
#[path = "entries.test.rs"]
mod tests;
