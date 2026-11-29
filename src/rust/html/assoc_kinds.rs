//! Rustdoc HTML conversion of the associated types and constants of an impl or trait.

use super::*;
use crate::model::{Kind, Symbol};
use serde_json::json;

/// Builds the symbol of an associated type from its declaration text.
pub(crate) fn assoc_type(text: &str, path: &str, sc: &Scope<'_>) -> Symbol {
    let body = text
        .trim_start_matches("type ")
        .trim_end_matches(';')
        .trim();
    let name = ident(body);
    let after = body[name.len()..].trim_start();
    let mut s = Symbol::new(format!("{path}::{name}"), Kind::TypeAlias, name);
    if let Some(b) = after.strip_prefix(':') {
        s.ext
            .insert("assoc_bounds".into(), json!(split_top(b, '+')));
    } else if let Some(t) = after.strip_prefix('=') {
        s.ty = Some(type_ref(t.trim(), sc));
    }
    s
}

/// Builds the symbol of an associated const from its declaration text.
pub(crate) fn assoc_const(text: &str, path: &str, sc: &Scope<'_>) -> Symbol {
    let body = text
        .trim_start_matches("const ")
        .trim_end_matches(';')
        .trim();
    let name = ident(body);
    let after = body[name.len()..].trim_start();
    let rest = after.strip_prefix(':').unwrap_or(after).trim();
    let (ty, value) = match find_top(rest, " = ") {
        Some(i) => (rest[..i].trim(), Some(rest[i + 3..].trim().to_string())),
        None => (rest, None),
    };
    let mut s = Symbol::new(format!("{path}::{name}"), Kind::Constant, name);
    if !ty.is_empty() {
        s.ty = Some(type_ref(ty, sc));
    }
    s.value = value;
    s
}
