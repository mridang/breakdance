//! Builds one symbol record from its declaration: kind, visibility, modifiers, attributes and the
//! parts that depend on the kind.

use super::annotate::annotate;
use super::callable::parse_callable_full;
use super::declared::{apply_callable, declared_type, enum_value};
use super::generics::type_params;
use super::kind::{intro_index, kind_of};
use super::lookup::lookup;
use super::modifiers::modifiers;
use super::text::frag_text;
use crate::languages::swift::dump::Sym;
use crate::model::{Kind, Symbol, Unresolved, Visibility};
use std::collections::{BTreeMap, BTreeSet};

/// Builds the symbol record of one live symbol, reporting an unmapped kind as unresolved.
pub(crate) fn build_symbol(
    s: &Sym,
    id: &str,
    own: &BTreeSet<String>,
    ids: &BTreeMap<String, String>,
    unresolved: &mut Vec<Unresolved>,
) -> Symbol {
    let last = s.path.last().cloned().unwrap_or_default();
    let name = last.split('(').next().unwrap_or(&last).to_string();
    let text = frag_text(&s.decl);
    let kid = s.kind.identifier.as_str();
    let kind = kind_of(kid, s.path.len() > 1);
    let mut sym = Symbol::new(id, kind, name.clone());
    if kind == Kind::Other {
        unresolved.push(Unresolved {
            symbol: Some(id.into()),
            reason: format!("unmapped symbol kind {kid}"),
        });
    }
    let (vis, extra) = visibility(&s.access);
    sym.visibility = vis;
    let intro = intro_index(s);
    let mut mods = modifiers(s, kid, intro, extra, &mut sym);
    for f in &s.decl {
        if f.kind == "attribute" {
            sym.annotations.push(f.spelling.clone());
        }
    }
    let lk = lookup(s);
    type_params(s, &text, &lk, ids, own, &mut sym);
    if let Some(parsed) = parse_callable_full(s, &text, ids, own) {
        apply_callable(s, &text, intro, parsed, &mut sym, &mut mods);
    }
    if kid == "swift.enum.case"
        && let Some(v) = enum_value(s, &text, intro)
    {
        sym.value = Some(v);
    }
    if let Some(ty) = declared_type(s, kid, &text, &lk, ids, own) {
        sym.ty = Some(ty);
    }
    let mut seen = BTreeSet::new();
    mods.retain(|m| seen.insert(m.clone()));
    sym.modifiers = mods;
    annotate(s, &name, &text, kid, &mut sym);
    sym
}

/// The visibility of an access word, and the modifier it adds: `open` is public, `package` is
/// internal, `fileprivate` is private.
fn visibility(access: &str) -> (Visibility, Option<&'static str>) {
    match access {
        "public" => (Visibility::Public, None),
        "open" => (Visibility::Public, Some("open")),
        "package" => (Visibility::Internal, Some("package")),
        "internal" => (Visibility::Internal, None),
        "fileprivate" => (Visibility::Private, Some("fileprivate")),
        "private" => (Visibility::Private, None),
        _ => (Visibility::Unknown, None),
    }
}
