//! The parts of a declaration that depend on its kind: the callable signature, the failable
//! marker of an initializer, the raw value of an enum case and the written type of a property.

use super::callable::Tail;

use super::property::property_type;
use super::text::{find_top, norm};
use super::types::make_type;
use crate::languages::swift::dump::Sym;
use crate::languages::swift::ext;
use crate::model::{Param, Signature, Symbol, TypeRef};
use std::collections::{BTreeMap, BTreeSet};

/// Records the signature of a callable on the symbol, along with its call-site labels, its
/// `async` and `rethrows` modifiers and, for an initializer, its failable marker.
///
/// An enum case without an associated value keeps no signature.
pub(crate) fn apply_callable(
    s: &Sym,
    text: &str,
    intro: Option<usize>,
    parsed: (Vec<Param>, Tail, Vec<String>),
    sym: &mut Symbol,
    mods: &mut Vec<String>,
) {
    let (params, tail, labels) = parsed;
    let kid = s.kind.identifier.as_str();
    if kid != "swift.enum.case" && kid != "swift.macro" || !params.is_empty() {
        sym.ext.insert(
            "param_labels".into(),
            ext::array(labels.iter().map(|l| ext::text(l))),
        );
    }
    if tail.is_async {
        mods.push("async".into());
    }
    if tail.rethrows {
        mods.push("rethrows".into());
    }
    if kid == "swift.init"
        && let Some(c) = failable(s, text, intro)
    {
        sym.ext.insert("failable".into(), ext::text(&c.to_string()));
    }
    let has_sig = kid != "swift.enum.case" || !params.is_empty();
    if has_sig {
        sym.signature = Some(Signature {
            params,
            returns: tail.returns,
            throws: tail.throws,
        });
    }
}

/// The `?` or `!` that makes an initializer failable, read from the text after its keyword.
fn failable(s: &Sym, text: &str, intro: Option<usize>) -> Option<char> {
    let i = intro?;
    let start: usize = s.decl[..=i].iter().map(|f| f.spelling.len()).sum();
    match text[start..].trim_start().chars().next() {
        Some(c @ ('?' | '!')) => Some(c),
        _ => None,
    }
}

/// The raw value of an enum case, the text after `=` in its declaration.
pub(crate) fn enum_value(s: &Sym, text: &str, intro: Option<usize>) -> Option<String> {
    let i = intro?;
    let start: usize = s.decl[..=i].iter().map(|f| f.spelling.len()).sum();
    let p = find_top(&text[start..], " = ")?;
    Some(norm(&text[start + p + 3..]))
}

/// The written type of a property, variable or constant, or of a typealias (its right-hand side,
/// without a `where` clause). Other kinds have none.
pub(crate) fn declared_type(
    s: &Sym,
    kid: &str,
    text: &str,
    lk: &BTreeMap<String, String>,
    ids: &BTreeMap<String, String>,
    own: &BTreeSet<String>,
) -> Option<TypeRef> {
    if matches!(
        kid,
        "swift.property" | "swift.type.property" | "swift.var" | "swift.ivar"
    ) {
        let t = property_type(s, text)?;
        return Some(make_type(&t, lk, ids, own));
    }
    if kid == "swift.typealias" {
        let p = find_top(text, " = ")?;
        let t = &text[p + 3..];
        let t = t.split(" where ").next().unwrap_or(t);
        return Some(make_type(t, lk, ids, own));
    }
    None
}
