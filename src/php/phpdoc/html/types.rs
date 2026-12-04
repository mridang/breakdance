//! Type and literal helpers for the phpDocumentor HTML reader: the text of a type fragment, the
//! nullable flag, and the literal value of a default.

use crate::php::input::{Literal, Ty};
use scraper::{ElementRef, Node};

use super::arith::int_expr;

/// Text of a type or signature fragment; a `<abbr title="\Ns\C">` gives the FQCN, not its label.
pub(crate) fn type_text(e: ElementRef) -> String {
    let mut out = String::new();
    for child in e.children() {
        match child.value() {
            Node::Text(t) => out.push_str(t),
            Node::Element(el) if el.name() == "abbr" && el.attr("title").is_some() => {
                out.push_str(el.attr("title").unwrap_or_default());
            }
            Node::Element(_) => {
                if let Some(inner) = ElementRef::wrap(child) {
                    out.push_str(&type_text(inner));
                }
            }
            _ => {}
        }
    }
    normalize_type(&out)
}

/// `? \Ns\A | null` becomes `?Ns\A|null`: whitespace (including NBSP) dropped, leading `\` removed.
pub(crate) fn normalize_type(raw: &str) -> String {
    let t: String = raw.chars().filter(|c| !c.is_whitespace()).collect();
    let (q, rest) = match t.strip_prefix('?') {
        Some(r) => ("?", r.to_string()),
        None => ("", t.clone()),
    };
    let parts: Vec<String> = rest
        .split('|')
        .map(|p| p.trim_start_matches('\\').to_string())
        .collect();
    format!("{q}{}", parts.join("|"))
}

/// The type node of a rendered type text, with its nullable flag; `None` when the text is empty.
pub(crate) fn ty(text: &str) -> Option<Ty> {
    if text.is_empty() {
        return None;
    }
    let nullable = text.starts_with('?') || text.split('|').any(|p| p.eq_ignore_ascii_case("null"));
    Some(Ty {
        text: text.to_string(),
        nullable,
    })
}

/// Literal default from the page: null, booleans, numbers and integer expressions, otherwise the
/// source text. phpDocumentor writes the keywords with a leading namespace `\`, as `\null`. A
/// non-finite float spelling (`inf`, `nan`) is read as null, as it cannot be written in JSON.
pub(crate) fn literal(src: &str) -> Literal {
    match src.trim_start_matches('\\') {
        "null" => Literal::Null,
        "true" => Literal::Bool(true),
        "false" => Literal::Bool(false),
        _ => src
            .parse::<i64>()
            .map(Literal::Int)
            .or_else(|_| {
                src.parse::<f64>().map(|f| {
                    if f.is_finite() {
                        Literal::Float(f)
                    } else {
                        Literal::Null
                    }
                })
            })
            .or_else(|_| int_expr(src).map(Literal::Int).ok_or(()))
            .unwrap_or_else(|_| Literal::Str(src.to_string())),
    }
}
