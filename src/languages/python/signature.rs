//! The text of one rendered Python signature, read as a callable's parameters and return type or
//! as an attribute's annotation and value. Round, square and curly brackets and string literals are
//! read by the shared base scanner.

use super::model::{ArgKind, Parameter};
use crate::base::html::Brackets;

/// A callable's parameters and return type, from `name(params) -> returns` as a function heading
/// is rendered. A heading with no parameter list has neither.
pub(super) fn callable(sig: &str) -> (Vec<Parameter>, Option<String>) {
    let scan = Brackets::default();
    let open_close = sig
        .find('(')
        .and_then(|open| scan.matching_close(sig, open).map(|close| (open, close)));
    match open_close {
        Some((open, close)) => (
            parameters(&sig[open + 1..close]),
            returns(&sig[close + 1..]),
        ),
        None => (vec![], None),
    }
}

/// The return type written after a parameter list, given as `-> type`.
fn returns(tail: &str) -> Option<String> {
    tail.trim()
        .strip_prefix("->")
        .map(|r| r.trim().to_string())
        .filter(|r| !r.is_empty())
}

/// An attribute's annotation and value, from `name: annotation = value`, `name: annotation`,
/// `name = value` or `name`.
pub(super) fn attribute(sig: &str) -> (Option<String>, Option<String>) {
    let scan = Brackets::default();
    let (head, value) = match scan.find_top(sig, "=") {
        Some(i) => (
            sig[..i].trim(),
            Some(sig[i + 1..].trim().to_string()).filter(|v| !v.is_empty()),
        ),
        None => (sig.trim(), None),
    };
    let annotation = scan
        .find_top(head, ":")
        .map(|i| head[i + 1..].trim().to_string())
        .filter(|a| !a.is_empty());
    (annotation, value)
}

/// Parameters of a rendered parameter list. A `/` marks the parameters before it as
/// positional-only, a bare `*` or `*name` makes the rest keyword-only. The list is split with the
/// default brackets, not `parameter_parts`: in Python a `<` or `>` in a default is a comparison,
/// so angle brackets must not open or close a group here.
fn parameters(inside: &str) -> Vec<Parameter> {
    let (out, _) = Brackets::default()
        .split_top(inside, ',')
        .into_iter()
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .fold((Vec::new(), false), |(out, keyword_only), p| match p {
            "/" => (positional_only(out), keyword_only),
            "*" => (out, true),
            _ => {
                if let Some(rest) = p.strip_prefix("**") {
                    (
                        appended(out, parameter(rest, ArgKind::VariadicKeyword)),
                        keyword_only,
                    )
                } else if let Some(rest) = p.strip_prefix('*') {
                    (
                        appended(out, parameter(rest, ArgKind::VariadicPositional)),
                        true,
                    )
                } else {
                    let kind = if keyword_only {
                        ArgKind::KeywordOnly
                    } else {
                        ArgKind::PositionalOrKeyword
                    };
                    (appended(out, parameter(p, kind)), keyword_only)
                }
            }
        });
    out
}

/// The parameters before a `/` marker, each now positional-only.
fn positional_only(params: Vec<Parameter>) -> Vec<Parameter> {
    params
        .into_iter()
        .map(|q| {
            if q.kind == ArgKind::PositionalOrKeyword {
                Parameter {
                    kind: ArgKind::PositionalOnly,
                    ..q
                }
            } else {
                q
            }
        })
        .collect()
}

/// The list with `item` added at its end.
fn appended(params: Vec<Parameter>, item: Parameter) -> Vec<Parameter> {
    params.into_iter().chain(std::iter::once(item)).collect()
}

/// Reads `name: annotation = default` for a parameter of `kind`. A missing part is `None`.
fn parameter(text: &str, kind: ArgKind) -> Parameter {
    let scan = Brackets::default();
    let (head, default) = match scan.find_top(text, "=") {
        Some(i) => (&text[..i], Some(text[i + 1..].trim().to_string())),
        None => (text, None),
    };
    let (name, annotation) = match scan.find_top(head, ":") {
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

#[cfg(test)]
#[path = "signature.test.rs"]
mod tests;
