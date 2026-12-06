//! How one field's value is read from the element it selected.

use super::walk::Walk;
use crate::base::html::{Docs, Links, Node, collapse_whitespace};
use scraper::Node as DomNode;

/// How a field reads the element it selected. Text reads drop the elements a field skips.
pub enum Read {
    /// The collapsed text under the element, with links shown as written.
    Text,
    /// The collapsed text under the element, with each link replaced by the name the page's
    /// `Links` gives it, or by its shown text when it has none.
    Linked,
    /// The text under the element exactly as the markup holds it.
    Raw,
    /// The collapsed text the element holds directly, leaving out its child elements.
    Own,
    /// The value of an attribute. An element without the attribute has no value.
    Attr(&'static str),
    /// Whether the selector matches at least one element. Read by the field, not per element.
    Exists,
    /// The docstring under the element, read with the docstring rules it names.
    Docs(&'static Docs),
    /// The plain text under the element, one line per block: each element named in the list
    /// starts a new line, every line is collapsed, empty lines are dropped and the rest join with
    /// newlines. Links are read as their text.
    Lines(&'static [&'static str]),
    /// A hand-written read of the element, for what the other reads cannot say. `None` means the
    /// element has no value.
    With(fn(Node<'_>) -> Option<String>),
    /// A hand-written read that gives several values from one element, in order. A field read
    /// once takes the first of them; a field that reads [`many`](super::Field::many) takes all.
    Each(fn(Node<'_>) -> Vec<String>),
}

impl Read {
    /// The text this read takes from one element, or none when the element has no such value.
    /// `skip` names the elements dropped from text reads, and `links` names links when given.
    pub fn of(&self, node: Node<'_>, skip: &[&str], links: Option<&dyn Links>) -> Option<String> {
        match self {
            Read::Text => Some(collapse_whitespace(&Walk::new(skip, None).text(node.0))),
            Read::Linked => Some(collapse_whitespace(&Walk::new(skip, links).text(node.0))),
            Read::Raw => Some(Walk::new(skip, None).text(node.0)),
            Read::Own => Some(node.own_text()),
            Read::Attr(name) => node.attr(name).map(str::to_string),
            Read::Docs(docs) => Some(docs.read(node)),
            Read::Lines(breaks) => Some(Self::lines(node, breaks)),
            Read::With(read) => read(node),
            Read::Each(read) => read(node).into_iter().next(),
            Read::Exists => None,
        }
    }

    /// Every text this read takes from one element: all the values of [`Read::Each`], and the one
    /// value, if any, of every other read.
    pub fn all(&self, node: Node<'_>, skip: &[&str], links: Option<&dyn Links>) -> Vec<String> {
        match self {
            Read::Each(read) => read(node),
            _ => self.of(node, skip, links).into_iter().collect(),
        }
    }

    /// The text under the element as lines: each element named in `breaks` starts a new line, and
    /// the collapsed, non-empty lines join with newlines.
    fn lines(node: Node<'_>, breaks: &[&str]) -> String {
        node.0
            .descendants()
            .map(|child| match child.value() {
                DomNode::Text(text) => text.to_string(),
                DomNode::Element(element) if breaks.contains(&element.name()) => "\n".to_string(),
                _ => String::new(),
            })
            .collect::<String>()
            .split('\n')
            .map(collapse_whitespace)
            .filter(|line| !line.is_empty())
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[cfg(test)]
#[path = "read.test.rs"]
mod tests;
