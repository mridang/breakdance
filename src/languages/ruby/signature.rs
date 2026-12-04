//! Text readers for signatures: the bracket-aware splitting and matching that type text and
//! parameter lists need, YARD's type notation in RBS spelling, the parameter list of a method
//! heading, and the kind each YARD parameter name stands for.

use super::model::YParam;
use crate::base::html::collapse_whitespace;
use crate::model::ParamKind;
use std::ops::ControlFlow::{Break, Continue};

/// A YARD parameter as (stripped name, kind, default).
pub(crate) type YardParam = (String, ParamKind, Option<String>);

/// Collapses runs of whitespace into single spaces and trims both ends.
pub(crate) fn norm(s: &str) -> String {
    collapse_whitespace(s)
}

/// Removes surrounding whitespace and a leading `::` from a constant path.
pub(crate) fn strip_abs(s: &str) -> &str {
    s.trim().trim_start_matches("::")
}

/// The change in bracket depth a character makes: an opening bracket adds one, a closing one takes
/// one away, and any other character changes nothing.
fn depth_change(c: char) -> i32 {
    match c {
        '(' | '[' | '{' => 1,
        ')' | ']' | '}' => -1,
        _ => 0,
    }
}

/// Index of the bracket closing the one at byte `start`, or none when it is never closed.
pub(crate) fn matching(s: &str, start: usize) -> Option<usize> {
    let closed =
        s.char_indices()
            .skip_while(|(i, _)| *i < start)
            .try_fold(0i32, |depth, (i, c)| match c {
                ')' | ']' | '}' if depth - 1 == 0 => Break(i),
                _ => Continue(depth + depth_change(c)),
            });
    match closed {
        Break(i) => Some(i),
        Continue(_) => None,
    }
}

/// Splits on `sep` where the bracket depth is zero. Each part is trimmed; a part before a separator
/// is kept even when it is empty, and a final part is kept only when it has text.
pub(crate) fn split_top(s: &str, sep: char) -> Vec<String> {
    let cuts: Vec<(usize, usize)> = s
        .char_indices()
        .scan(0i32, |depth, (i, c)| {
            *depth += depth_change(c);
            Some((i, c, *depth))
        })
        .filter(|(_, c, depth)| *c == sep && *depth == 0)
        .map(|(i, c, _)| (i, c.len_utf8()))
        .collect();
    let starts = std::iter::once(0).chain(cuts.iter().map(|(i, len)| i + len));
    let ends = cuts.iter().map(|(i, _)| *i).chain(std::iter::once(s.len()));
    let parts: Vec<&str> = starts.zip(ends).map(|(from, to)| &s[from..to]).collect();
    let last = parts.len().saturating_sub(1);
    parts
        .into_iter()
        .enumerate()
        .filter(|(at, part)| *at < last || !part.trim().is_empty())
        .map(|(_, part)| part.trim().to_string())
        .collect()
}

/// YARD type notation to RBS spelling: hashes and braces become brackets, `=>` becomes a comma, and
/// `Boolean` becomes `bool`. Several types are joined as a union.
pub(crate) fn yard_types(types: &[String]) -> String {
    types
        .iter()
        .map(|t| {
            let t = t
                .replace("=>", ",")
                .replace(['<', '{'], "[")
                .replace(['>', '}'], "]");
            if t == "Boolean" {
                "bool".to_string()
            } else {
                t.replace("Boolean", "bool")
            }
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

/// The parameters of a method heading, in order: `(a, b = 1)` gives `a` and `b` with its default.
/// Text with no parameter list gives none. `rest` is the text that follows the method's name.
pub(crate) fn heading_params(rest: &str) -> Vec<YParam> {
    let rest = rest.trim_start();
    if !rest.starts_with('(') {
        return vec![];
    }
    match matching(rest, 0) {
        Some(close) => split_top(&rest[1..close], ',')
            .iter()
            .map(|p| param(p))
            .collect(),
        None => vec![],
    }
}

/// One parameter in YARD's spelling: `*rest`, `**opts` and `&blk` keep their prefix; `times:` is a
/// keyword with its default; `loud = false` is a positional with its default.
fn param(text: &str) -> YParam {
    let p = text.trim();
    if p.starts_with(['&', '*']) {
        return YParam {
            name: p.to_string(),
            default: None,
        };
    }
    if let Some((left, right)) = p.split_once('=')
        && is_word(left.trim())
    {
        return YParam {
            name: left.trim().to_string(),
            default: Some(right.trim().to_string()),
        };
    }
    if let Some((left, right)) = p.split_once(':')
        && is_word(left.trim())
    {
        let right = right.trim();
        return YParam {
            name: format!("{}:", left.trim()),
            default: (!right.is_empty()).then(|| right.to_string()),
        };
    }
    YParam {
        name: p.to_string(),
        default: None,
    }
}

/// True when the text is a non-empty run of letters, digits and underscores.
fn is_word(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || c == '_')
}

/// Classifies each YARD parameter by its name, keeping its default: `&` is a block, `**` a keyword
/// catch-all, `*` a catch-all, a trailing `:` a keyword, and anything else a positional.
pub(crate) fn classify(yp: &[YParam]) -> Vec<YardParam> {
    yp.iter()
        .map(|p| {
            let n = p.name.as_str();
            if let Some(x) = n.strip_prefix('&') {
                (x.to_string(), ParamKind::Block, None)
            } else if let Some(x) = n.strip_prefix("**") {
                (x.to_string(), ParamKind::KeywordVariadic, None)
            } else if let Some(x) = n.strip_prefix('*') {
                (x.to_string(), ParamKind::Variadic, None)
            } else if let Some(x) = n.strip_suffix(':') {
                (x.to_string(), ParamKind::KeywordOnly, p.default.clone())
            } else {
                (n.to_string(), ParamKind::Positional, p.default.clone())
            }
        })
        .collect()
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "signature.test.rs"]
mod tests;
