//! Rules for public objects that disappear, change kind, or stop declaring a supertype.

use super::facts::Facts;
use super::hit::{Hit, at_new, sym_hit};
use crate::ir::vocab::SymbolKind;

/// Members Object already declares: removing an override leaves the inherited member in place.
const OBJECT_MEMBERS: [&str; 5] = ["toString", "hashCode", "==", "runtimeType", "noSuchMethod"];

/// Public symbols of the old snapshot that the new one no longer has by qualified name. An enum's
/// constructors do not count, because an enum cannot be constructed outside its library.
pub(super) fn object_removed(f: &Facts) -> Vec<Hit> {
    let mut out = Vec::new();
    for q in &f.old.pubsym {
        let s = &f.old.syms[q];
        if f.new.syms.contains_key(q) || OBJECT_MEMBERS.contains(&s.name.as_str()) {
            continue;
        }
        let enum_ctor = s.kind == Some(SymbolKind::Constructor)
            && s.parent
                .as_ref()
                .and_then(|p| f.old.syms.get(p))
                .is_some_and(|p| p.kind == Some(SymbolKind::Enum));
        if !enum_ctor {
            out.push(sym_hit(s, q, ""));
        }
    }
    out
}

/// A supertype the old snapshot declares is no longer declared (matched by written text).
pub(super) fn supertype_removed(f: &Facts) -> Vec<Hit> {
    let mut out = Vec::new();
    for q in f.both() {
        let new_supers = f.new.supers.get(q).map(Vec::as_slice).unwrap_or(&[]);
        for t in f.old.supers.get(q).into_iter().flatten() {
            if !new_supers.contains(t) {
                out.push(at_new(f, q, t.as_str()));
            }
        }
    }
    out
}

/// A type changes between class, mixin, enum and extension under the same name, so code written
/// for the old kind stops compiling.
pub(super) fn object_changed_kind(f: &Facts) -> Vec<Hit> {
    let is_type = |k: Option<SymbolKind>| {
        matches!(
            k,
            Some(SymbolKind::Class | SymbolKind::Mixin | SymbolKind::Enum | SymbolKind::Extension)
        )
    };
    f.both()
        .into_iter()
        .filter(|q| {
            let (old, new) = (f.old.syms[*q].kind, f.new.syms[*q].kind);
            is_type(old) && is_type(new) && old != new
        })
        .map(|q| {
            let word = f.new.syms[q].kind_word.clone();
            at_new(f, q, word)
        })
        .collect()
}
