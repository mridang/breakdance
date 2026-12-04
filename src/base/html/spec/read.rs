//! How one field's value is read from the element it selected.

use super::walk::Walk;
use crate::base::html::{Docs, Links, Node, collapse_whitespace};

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
            Read::Exists => None,
        }
    }
}

#[cfg(test)]
#[path = "read.test.rs"]
mod tests;
