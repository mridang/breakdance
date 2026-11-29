//! Rustdoc HTML conversion of apply_callable, receiver_kind.

use super::*;
use crate::model::{Kind, Param, ParamKind, Signature, Symbol};
use serde_json::json;

/// Sets the signature, the kind (`Method` with a receiver, else `Function`), the modifiers and
/// the receiver in `ext["self_receiver"]`.
pub(crate) fn apply_callable(sym: &mut Symbol, c: &Callable, sc: &Scope) {
    let mut params = vec![];
    let mut recv: Option<(&'static str, String)> = None;
    for p in &c.params {
        if let Some(kind) = receiver_kind(p) {
            recv = Some((kind, p.clone()));
            continue;
        }
        if p == "..." {
            params.push(Param {
                name: "...".into(),
                kind: ParamKind::Variadic,
                ty: None,
                optional: false,
                default: None,
            });
            continue;
        }
        let (name, ty) = split_colon(p).unwrap_or_else(|| (p.clone(), String::new()));
        params.push(Param {
            name: name.trim_start_matches("mut ").to_string(),
            kind: ParamKind::Positional,
            ty: (!ty.is_empty()).then(|| type_ref(&ty, sc)),
            optional: false,
            default: None,
        });
    }
    sym.kind = if recv.is_some() {
        Kind::Method
    } else {
        Kind::Function
    };
    sym.signature = Some(Signature {
        params,
        returns: c.ret.as_deref().map(|r| type_ref(r, sc)),
        throws: vec![],
    });
    sym.modifiers.extend(c.modifiers.iter().cloned());
    if let Some((kind, text)) = recv {
        sym.ext.insert(
            "self_receiver".into(),
            json!({ "kind": kind, "text": text }),
        );
    }
}

pub(crate) fn receiver_kind(p: &str) -> Option<&'static str> {
    let words: Vec<String> = p
        .split_whitespace()
        .map(|w| {
            if w.starts_with("&'") {
                "&".to_string()
            } else {
                w.to_string()
            }
        })
        .collect();
    let s = words.join(" ");
    match s.as_str() {
        "self" | "mut self" => Some("value"),
        "&self" | "& self" => Some("ref"),
        "&mut self" | "& mut self" => Some("ref_mut"),
        _ if s.starts_with("self:") || s.starts_with("mut self:") => Some("typed"),
        _ => None,
    }
}
