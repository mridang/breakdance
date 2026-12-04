//! Docstrings in both directions: the text of a page's description becomes `///` comment lines,
//! and a raw docstring the page wrote loses its comment markers.

use crate::base::html::Node;

/// The text of an element as the markup holds it, with its line breaks and inner spacing kept. The
/// shared reader collapses whitespace, which would change the paragraphs a description is made of
/// and the source a member page shows.
pub(crate) fn raw_text(node: Node<'_>) -> String {
    node.0.text().collect()
}

/// The lines of a description, to be written as `///` comments.
pub(crate) struct DocLines<'a>(&'a str);

impl<'a> DocLines<'a> {
    /// The description text.
    pub(crate) fn new(text: &'a str) -> Self {
        Self(text)
    }

    /// Each line prefixed with `/// `, with trailing spaces dropped, joined by newlines.
    pub(crate) fn render(&self) -> String {
        self.0
            .lines()
            .map(|l| format!("/// {l}").trim_end().to_string())
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// The docstring without its comment markers, or `None` when nothing is left of it. Both `///`
/// lines and `/** */` blocks are read.
pub(crate) fn strip_markers(raw: &str) -> Option<String> {
    let lines: Vec<String> = raw
        .lines()
        .map(|l| {
            let l = l.trim_start();
            match l.strip_prefix("///") {
                Some(r) => r.strip_prefix(' ').unwrap_or(r).to_string(),
                None => l
                    .trim_start_matches("/**")
                    .trim_end_matches("*/")
                    .trim_start_matches('*')
                    .trim()
                    .to_string(),
            }
        })
        .collect();
    let t = lines.join("\n").trim().to_string();
    (!t.is_empty()).then_some(t)
}

#[cfg(test)]
#[path = "docs.test.rs"]
mod tests;
