//! The span of a callable's parameter list in its declaration text, and the parsing of its
//! parameters.

use super::params::parse_param;
use super::text::{delta, split_top};
use crate::languages::swift::dump::Sym;
use crate::model::Param;
use std::collections::{BTreeMap, BTreeSet};

/// The byte index of the `(` that opens the parameter list, after the introducer keyword.
///
/// Only text-kind fragments count, so an operator name is not mistaken for a generic bracket.
pub(super) fn params_open(s: &Sym, text: &str, intro_end: usize) -> Option<usize> {
    let mut mask = Vec::with_capacity(text.len());
    for f in &s.decl {
        mask.extend(std::iter::repeat_n(f.kind == "text", f.spelling.len()));
    }
    let mut d = 0;
    let mut prev = None;
    for (i, c) in text[intro_end..].char_indices() {
        let at = intro_end + i;
        if mask.get(at).copied().unwrap_or(false) {
            match c {
                '<' => d += 1,
                '>' if prev != Some('-') => d -= 1,
                '(' if d == 0 => return Some(at),
                _ => {}
            }
        }
        prev = Some(c);
    }
    None
}

/// The byte index of the `)` that closes the parenthesis opened at `open`.
pub(super) fn closing_paren(text: &str, open: usize) -> Option<usize> {
    let mut depth = 0;
    let mut prev = None;
    for (i, c) in text[open..].char_indices() {
        depth += delta(prev, c);
        prev = Some(c);
        if depth == 0 {
            return Some(open + i);
        }
    }
    None
}

/// Reads every parameter in the list, with its call-site label, in order.
pub(super) fn parse_params(
    inner: &str,
    lookup: &BTreeMap<String, String>,
    ids: &BTreeMap<String, String>,
    own: &BTreeSet<String>,
) -> (Vec<Param>, Vec<String>) {
    let mut params = Vec::new();
    let mut labels = Vec::new();
    for (i, chunk) in split_top(inner, ',').into_iter().enumerate() {
        if chunk.is_empty() {
            continue;
        }
        let (param, label) = parse_param(&chunk, i, lookup, ids, own);
        params.push(param);
        labels.push(label);
    }
    (params, labels)
}
