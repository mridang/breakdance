//! The text of an element: its raw and collapsed text, its where-clause and its docstring.

use super::node::{Node, Skip};
use crate::base::html::collapse_whitespace;
use scraper::ElementRef;

impl<'a> Node<'a> {
    /// The text under the element, with the skipped descendants left out. Not normalised.
    pub(crate) fn raw_text(self, skip: Skip) -> String {
        let mut out = String::new();
        self.push_text(skip, &mut out);
        out
    }

    fn push_text(self, skip: Skip, out: &mut String) {
        for child in self.0.children() {
            if let Some(t) = child.value().as_text() {
                out.push_str(t);
            } else if let Some(c) = ElementRef::wrap(child).map(Node) {
                if !skip.skips(c) {
                    c.push_text(skip, out);
                }
            }
        }
    }

    /// The text under the element, whitespace collapsed.
    pub(crate) fn text(self, skip: Skip) -> String {
        collapse_whitespace(&self.raw_text(skip))
    }

    /// The where-clause under this element, normalised; empty when it has none.
    pub(crate) fn where_clause(self) -> String {
        self.first(".where")
            .map(|w| w.text(Skip::Nothing))
            .unwrap_or_default()
    }

    /// The docstring that follows a member. A member inside a `summary` has its docstring after
    /// that summary, so the search starts there.
    pub(crate) fn docblock(self) -> Option<String> {
        let anchor = match self.parent() {
            Some(p) if p.tag() == "summary" => p,
            _ => self,
        };
        let next = anchor.following().next()?;
        next.has("docblock").then(|| next.text(Skip::Nothing))
    }
}
