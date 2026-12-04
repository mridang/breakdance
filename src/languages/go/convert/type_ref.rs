//! Reads Go type text into a model type reference, including its origin and type arguments.

use super::context::ConvertContext;
use super::origin::classify;
use crate::languages::go::text::matching_bracket;
use crate::model::*;

/// Builds a type reference from Go type text, classifying its origin and its type arguments.
pub fn type_ref(cx: &ConvertContext<'_>, text: &str) -> TypeRef {
    let text = text.trim();
    let mut t = TypeRef::text(text);
    if text.starts_with('*') {
        t.nullable = Some(true);
    }
    if let Some(rest) = text.strip_prefix("untyped ") {
        if !rest.is_empty() {
            t.origin = Origin::Builtin;
        }
        return t;
    }
    let Some(head) = element_head(text) else {
        return t;
    };
    let end = head
        .find(|c: char| !(c.is_alphanumeric() || "_./-~".contains(c)))
        .unwrap_or(head.len());
    let (run, rest) = head.split_at(end);
    if run.is_empty() || run == "func" || run == "struct" || run == "interface" {
        return t;
    }
    if cx.tparams.iter().any(|p| p == run) {
        t.origin = Origin::TypeParam;
        return t;
    }
    classify(cx, run, &mut t);
    if let Some(inner) = rest.strip_prefix('[')
        && let Some(i) = matching_bracket(rest)
        && i == rest.len() - 1
    {
        t.args = crate::languages::go::text::split_top(&inner[..inner.len() - 1], ',')
            .iter()
            .map(|a| type_ref(cx, a))
            .collect();
    }
    t
}

fn element_head(text: &str) -> Option<&str> {
    let mut h = text;
    loop {
        if let Some(r) = h.strip_prefix('*') {
            h = r;
        } else if let Some(r) = h.strip_prefix("<-chan ") {
            h = r;
        } else if let Some(r) = h.strip_prefix("chan<- ") {
            h = r;
        } else if let Some(r) = h.strip_prefix("chan ") {
            h = r;
        } else if let Some(r) = h.strip_prefix("...") {
            h = r;
        } else if let Some(r) = h.strip_prefix('~') {
            h = r;
        } else if h.starts_with("map[") {
            let i = matching_bracket(&h[3..])?;
            h = &h[3 + i + 1..];
        } else if h.starts_with('[') {
            let i = matching_bracket(h)?;
            h = &h[i + 1..];
        } else {
            return Some(h);
        }
    }
}
