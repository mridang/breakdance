//! Reads the parameters of a rendered signature: names, kinds, annotations and defaults.

use super::*;

/// The kind of a parameter, as the rendered signature marks it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::python) enum ArgKind {
    PositionalOrKeyword,
    PositionalOnly,
    KeywordOnly,
    VariadicPositional,
    VariadicKeyword,
}

impl ArgKind {
    /// The name the adapter records for this kind in a symbol's `ext`.
    pub(in crate::python) fn as_str(self) -> &'static str {
        match self {
            Self::PositionalOrKeyword => "positional or keyword",
            Self::PositionalOnly => "positional-only",
            Self::KeywordOnly => "keyword-only",
            Self::VariadicPositional => "variadic positional",
            Self::VariadicKeyword => "variadic keyword",
        }
    }
}

/// One parameter of a rendered signature. Its annotation and default stay text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::python) struct Parameter {
    pub(in crate::python) name: String,
    pub(in crate::python) kind: ArgKind,
    pub(in crate::python) annotation: Option<String>,
    pub(in crate::python) default: Option<String>,
}

fn raw_param(text: &str, kind: ArgKind) -> Parameter {
    let (head, default) = match find_top(text, "=") {
        Some(i) => (&text[..i], Some(text[i + 1..].trim().to_string())),
        None => (text, None),
    };
    let (name, annotation) = match find_top(head, ":") {
        Some(i) => (&head[..i], Some(head[i + 1..].trim().to_string())),
        None => (head, None),
    };
    Parameter {
        name: name.trim().to_string(),
        kind,
        annotation: annotation.filter(|a| !a.is_empty()),
        default: default.filter(|d| !d.is_empty()),
    }
}
/// Parameters of a rendered signature. A `/` marks the parameters before it as
/// positional-only, a bare `*` or `*name` makes the rest keyword-only.
pub(super) fn parse_params(inside: &str) -> Vec<Parameter> {
    let mut out: Vec<Parameter> = vec![];
    let mut keyword_only = false;
    for piece in split_top_commas(inside) {
        let p = piece.trim();
        if p.is_empty() {
            continue;
        }
        if p == "/" {
            for q in out
                .iter_mut()
                .filter(|q| q.kind == ArgKind::PositionalOrKeyword)
            {
                q.kind = ArgKind::PositionalOnly;
            }
        } else if p == "*" {
            keyword_only = true;
        } else if let Some(rest) = p.strip_prefix("**") {
            out.push(raw_param(rest, ArgKind::VariadicKeyword));
        } else if let Some(rest) = p.strip_prefix('*') {
            out.push(raw_param(rest, ArgKind::VariadicPositional));
            keyword_only = true;
        } else {
            let kind = if keyword_only {
                ArgKind::KeywordOnly
            } else {
                ArgKind::PositionalOrKeyword
            };
            out.push(raw_param(p, kind));
        }
    }
    out
}
/// `name(params) -> returns` as a function heading is rendered.
pub(super) fn parse_callable(sig: &str) -> (Vec<Parameter>, Option<String>) {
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
