//! A `div.block`: the description text of a declaration, with its paragraphs kept apart.

use super::node::Node;
use crate::base::html::collapse_whitespace;

/// A description block.
#[derive(Clone, Copy)]
pub(crate) struct Block<'a>(Node<'a>);

impl<'a> Block<'a> {
    /// Elements whose text starts a new line.
    const BREAKS: [&'static str; 7] = ["p", "br", "li", "pre", "div", "dd", "dt"];

    pub(crate) fn new(node: Node<'a>) -> Self {
        Self(node)
    }

    /// The text with the paragraphs on their own lines, each line collapsed and empty ones dropped.
    pub(crate) fn text(self) -> String {
        let mut out = String::new();
        for n in self.0.element().descendants() {
            if let Some(t) = n.value().as_text() {
                out.push_str(t);
            } else if let Some(el) = n.value().as_element() {
                if Self::BREAKS.iter().any(|b| *b == el.name()) {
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
}
