//! Block text with paragraphs kept apart, and the doc comment the rules read from the docs.

use super::docs::Docs;
use crate::base::html::collapse_whitespace;
use scraper::ElementRef;

/// Text of a block with the paragraphs kept apart.
pub(crate) fn block_text(e: ElementRef) -> String {
    let mut out = String::new();
    for n in e.descendants() {
        if let Some(t) = n.value().as_text() {
            out.push_str(t);
        } else if let Some(el) = n.value().as_element() {
            if matches!(el.name(), "p" | "br" | "li" | "pre" | "div" | "dd" | "dt") {
                out.push('\n');
            }
        }
    }
    out.split('\n')
        .map(collapse_whitespace)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// The docs as the raw comment would show them, for the rules that read tags.
pub(crate) fn doc_comment(docs: &Docs) -> Option<String> {
    let mut lines = Vec::new();
    if let Some(t) = &docs.text {
        lines.push(t.clone());
    }
    if let Some(m) = &docs.message {
        lines.push(if m.is_empty() {
            "@deprecated".to_string()
        } else {
            format!("@deprecated {m}")
        });
    }
    lines.extend(docs.notes.iter().cloned());
    (!lines.is_empty()).then(|| lines.join("\n"))
}
