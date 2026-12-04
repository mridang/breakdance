//! Callable declarations: the parameter list and the tail (`async`, `throws`, return type) of a
//! function, method, initializer, subscript, enum case or macro.

use super::kind::intro_index;
use super::lookup::lookup;
use super::span::{closing_paren, params_open, parse_params};
use super::tail::{empty_tail, parse_tail};
use crate::languages::swift::dump::Sym;
use crate::model::{Param, TypeRef};
use std::collections::{BTreeMap, BTreeSet};

/// What follows a callable's parameter list: whether it is `async` or `rethrows`, its thrown types
/// and its return type.
pub(crate) struct Tail {
    /// Whether the declaration is `async`.
    pub(crate) is_async: bool,
    /// Whether the declaration is `rethrows`.
    pub(crate) rethrows: bool,
    /// The thrown types: `any Error` for a plain `throws`, the written type for typed throws.
    pub(crate) throws: Vec<TypeRef>,
    /// The return type, when one is written.
    pub(crate) returns: Option<TypeRef>,
}

/// The parameters and tail of a callable-like declaration, read from the symbol alone.
pub(crate) fn parse_callable(s: &Sym, text: &str) -> Option<(Vec<Param>, Tail)> {
    let (params, tail, _) = parse_callable_full(s, text, &BTreeMap::new(), &BTreeSet::new())?;
    Some((params, tail))
}

/// The parameters, the tail and the call-site argument labels of a callable declaration.
///
/// Returns `None` for a kind that cannot take parameters, or when the parentheses do not close.
/// A declaration with no parameter list gives empty parameters and a plain tail.
pub(crate) fn parse_callable_full(
    s: &Sym,
    text: &str,
    ids: &BTreeMap<String, String>,
    own: &BTreeSet<String>,
) -> Option<(Vec<Param>, Tail, Vec<String>)> {
    let kind = s.kind.identifier.as_str();
    if !matches!(
        kind,
        "swift.method"
            | "swift.type.method"
            | "swift.func"
            | "swift.func.op"
            | "swift.init"
            | "swift.subscript"
            | "swift.type.subscript"
            | "swift.enum.case"
            | "swift.macro"
    ) {
        return None;
    }
    let idx = intro_index(s)?;
    let intro_end: usize = s.decl[..=idx].iter().map(|f| f.spelling.len()).sum();
    let Some(open) = params_open(s, text, intro_end) else {
        return Some((vec![], empty_tail(), vec![]));
    };
    let close = closing_paren(text, open)?;
    let lookup = lookup(s);
    let inner = &text[open + 1..close];
    let after = text[close + 1..].trim();
    let (params, labels) = parse_params(inner, &lookup, ids, own);
    let tail = parse_tail(after, &lookup, ids, own);
    Some((params, tail, labels))
}
