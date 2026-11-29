//! Reads the parameters of a rendered signature: names, kinds, annotations and defaults.

use super::*;

pub(super) struct RawParam {
    pub(super) name: String,
    pub(super) kind: &'static str,
    pub(super) ann: Option<String>,
    pub(super) default: Option<String>,
}
pub(super) fn raw_param(text: &str, kind: &'static str) -> RawParam {
    let (head, default) = match find_top(text, "=") {
        Some(i) => (&text[..i], Some(text[i + 1..].trim().to_string())),
        None => (text, None),
    };
    let (name, ann) = match find_top(head, ":") {
        Some(i) => (&head[..i], Some(head[i + 1..].trim().to_string())),
        None => (head, None),
    };
    RawParam {
        name: name.trim().to_string(),
        kind,
        ann: ann.filter(|a| !a.is_empty()),
        default: default.filter(|d| !d.is_empty()),
    }
}
/// Parameters of a rendered signature. A `/` marks the parameters before it as
/// positional-only, a bare `*` or `*name` makes the rest keyword-only.
pub(super) fn parse_params(inside: &str) -> Vec<RawParam> {
    let mut out: Vec<RawParam> = vec![];
    let mut keyword_only = false;
    for piece in split_top_commas(inside) {
        let p = piece.trim();
        if p.is_empty() {
            continue;
        }
        if p == "/" {
            for q in out.iter_mut().filter(|q| q.kind == "positional or keyword") {
                q.kind = "positional-only";
            }
        } else if p == "*" {
            keyword_only = true;
        } else if let Some(rest) = p.strip_prefix("**") {
            out.push(raw_param(rest, "variadic keyword"));
        } else if let Some(rest) = p.strip_prefix('*') {
            out.push(raw_param(rest, "variadic positional"));
            keyword_only = true;
        } else {
            let kind = if keyword_only {
                "keyword-only"
            } else {
                "positional or keyword"
            };
            out.push(raw_param(p, kind));
        }
    }
    out
}
/// `name(params) -> returns` as a function heading is rendered.
pub(super) fn parse_callable(sig: &str) -> (Vec<RawParam>, Option<String>) {
    let Some(open) = sig.find('(') else {
        return (vec![], None);
    };
    let Some(close) = matching_close(sig, open) else {
        return (vec![], None);
    };
    let returns = sig[close + 1..]
        .trim()
        .strip_prefix("->")
        .map(|r| r.trim().to_string())
        .filter(|r| !r.is_empty());
    (parse_params(&sig[open + 1..close]), returns)
}
/// `name: annotation = value`, `name: annotation`, `name = value` or `name`.
pub(super) fn parse_attribute(sig: &str) -> (Option<String>, Option<String>) {
    let (head, value) = match find_top(sig, "=") {
        Some(i) => (
            sig[..i].trim(),
            Some(sig[i + 1..].trim().to_string()).filter(|v| !v.is_empty()),
        ),
        None => (sig.trim(), None),
    };
    let ann = find_top(head, ":")
        .map(|i| head[i + 1..].trim().to_string())
        .filter(|a| !a.is_empty());
    (ann, value)
}
