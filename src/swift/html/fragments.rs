//! Declaration fragments: the token classes DocC puts on rendered code, read into fragment records.

use super::sig::{Fragment, FragmentKind};
use scraper::{ElementRef, node::Node};

/// Declaration fragments from the token classes DocC puts on the rendered code. Text outside any
/// token class is kept as plain text, and wrapping elements are walked through.
pub(super) fn fragments(e: ElementRef, out: &mut Vec<Fragment>) {
    for child in e.children() {
        match child.value() {
            Node::Text(t) => push(out, FragmentKind::Text, &t.text),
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
pub(super) fn token_kind(class: &str) -> Option<FragmentKind> {
    let known = class.split_whitespace().find_map(|c| match c {
        "token-keyword" => Some(FragmentKind::Keyword),
        "token-identifier" => Some(FragmentKind::Identifier),
        "token-externalParam" => Some(FragmentKind::ExternalParam),
        "token-internalParam" => Some(FragmentKind::InternalParam),
        "token-genericParameter" => Some(FragmentKind::GenericParameter),
        "token-attribute" => Some(FragmentKind::Attribute),
        "type-identifier-link" | "token-typeIdentifier" => Some(FragmentKind::TypeIdentifier),
        _ => None,
    });
    known.or_else(|| class.contains("token-").then_some(FragmentKind::Text))
}

/// Appends a fragment unless its text is empty.
pub(super) fn push(out: &mut Vec<Fragment>, kind: FragmentKind, spelling: &str) {
    if !spelling.is_empty() {
        out.push(Fragment {
            kind,
            spelling: spelling.to_string(),
        });
    }
}
