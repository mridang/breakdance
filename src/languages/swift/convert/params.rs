//! One parameter of a callable declaration: its label, name, kind, type and default.

use super::text::find_top;
use super::types::make_type;
use crate::model::{Param, ParamKind};
use std::collections::{BTreeMap, BTreeSet};

/// Reads one parameter chunk, such as `_ value: Int = 0`, and returns it with its call-site label.
///
/// A parameter with no written name gets `_<position>` as its name and `_` as its label. The
/// kind follows the label and the type: `...` is variadic, `inout` by reference, a function type a
/// block, an unlabelled one positional and anything else keyword-only.
pub(crate) fn parse_param(
    chunk: &str,
    i: usize,
    lookup: &BTreeMap<String, String>,
    ids: &BTreeMap<String, String>,
    own: &BTreeSet<String>,
) -> (Param, String) {
    let (names, rest) = match find_top(chunk, ":") {
        Some(p) => (
            chunk[..p].trim().to_string(),
            chunk[p + 1..].trim().to_string(),
        ),
        None => (String::new(), chunk.trim().to_string()),
    };
    let toks: Vec<&str> = names.split_whitespace().collect();
    let (label, name) = match toks.as_slice() {
        [] => ("_".to_string(), format!("_{i}")),
        [one] => (one.to_string(), one.to_string()),
        [a, b, ..] => (a.to_string(), b.to_string()),
    };
    let (mut ty_text, default) = match find_top(&rest, " = ") {
        Some(p) => (
            rest[..p].trim().to_string(),
            Some(rest[p + 3..].trim().to_string()),
        ),
        None => (rest.clone(), None),
    };
    let mut pk = if label == "_" {
        ParamKind::PositionalOnly
    } else {
        ParamKind::KeywordOnly
    };
    let mut is_inout = false;
    if let Some(r) = ty_text.strip_prefix("inout ") {
        ty_text = r.trim().to_string();
        is_inout = true;
    }
    let mut variadic = false;
    if let Some(r) = ty_text.strip_suffix("...") {
        ty_text = r.trim().to_string();
        variadic = true;
    }
    if variadic {
        pk = ParamKind::Variadic;
    } else if is_inout {
        pk = ParamKind::ByRef;
    } else if is_closure(&ty_text) {
        pk = ParamKind::Block;
    }
    let ty = if ty_text.is_empty() {
        None
    } else {
        Some(make_type(&ty_text, lookup, ids, own))
    };
    let param = Param {
        name,
        kind: pk,
        ty,
        optional: default.is_some(),
        default,
    };
    (param, label)
}

/// Whether a parameter type is a function type, which the snapshot calls a block. Attributes such
/// as `@escaping` and optional marks are ignored.
fn is_closure(t: &str) -> bool {
    let mut t = t.trim();
    while let Some(r) = t.strip_prefix('@') {
        t = r.split_once(' ').map(|x| x.1).unwrap_or("").trim();
    }
    let t = t.trim_end_matches(['?', '!']);
    find_top(t, "->").is_some()
        || find_top(t.trim_start_matches('(').trim_end_matches(')'), "->").is_some()
}
