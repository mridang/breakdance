//! Declaration fragments: the token classes DocC puts on rendered code, read into fragment records.

use scraper::{ElementRef, node::Node};
use serde_json::{Value, json};

/// Declaration fragments from the token classes DocC puts on the rendered code. Text outside any
/// token class is kept as plain text, and wrapping elements are walked through.
pub(super) fn fragments(e: ElementRef, out: &mut Vec<Value>) {
    for child in e.children() {
        match child.value() {
            Node::Text(t) => push(out, "text", &t.text.to_string()),
            Node::Element(_) => {
                let Some(c) = ElementRef::wrap(child) else {
                    continue;
                };
                let class = c.value().attr("class").unwrap_or("");
                match token_kind(class) {
                    Some(k) => push(out, k, &c.text().collect::<String>()),
                    None => fragments(c, out),
                }
            }
            _ => {}
        }
    }
}

/// The fragment kind for a DocC token class, or `None` for an element that is not a token.
pub(super) fn token_kind(class: &str) -> Option<&'static str> {
    let known = class.split_whitespace().find_map(|c| match c {
        "token-keyword" => Some("keyword"),
        "token-identifier" => Some("identifier"),
        "token-externalParam" => Some("externalParam"),
        "token-internalParam" => Some("internalParam"),
        "token-genericParameter" => Some("genericParameter"),
        "token-attribute" => Some("attribute"),
        "type-identifier-link" | "token-typeIdentifier" => Some("typeIdentifier"),
        _ => None,
    });
    known.or_else(|| class.contains("token-").then_some("text"))
}

/// Appends a fragment unless its text is empty.
pub(super) fn push(out: &mut Vec<Value>, kind: &str, spelling: &str) {
    if !spelling.is_empty() {
        out.push(json!({"kind": kind, "spelling": spelling}));
    }
}
