//! A child node of an element: a run of text, or another element. The element methods that read
//! the children as text nodes and elements live here.

use super::element::Element;
use crate::base::html::collapse_whitespace;
use scraper::{ElementRef, node::Node};

/// One child of an element. Comments and other nodes are not children a page object reads.
pub(crate) enum Child<'a> {
    /// A run of text, as written.
    Text(&'a str),
    /// An element.
    Element(Element<'a>),
}

impl<'a> Element<'a> {
    /// Every child node that is text or an element, in document order.
    pub(crate) fn content(&self) -> Vec<Child<'a>> {
        self.node()
            .children()
            .filter_map(|node| match node.value() {
                Node::Text(text) => Some(Child::Text(text)),
                Node::Element(_) => ElementRef::wrap(node).map(|e| Child::Element(Element::new(e))),
                _ => None,
            })
            .collect()
    }

    /// The text, leaving out the subtrees of elements with one of the `skip` classes.
    pub(crate) fn text_skipping(&self, skip: &[&str]) -> String {
        let mut out = String::new();
        self.push_text(skip, &mut out);
        collapse_whitespace(&out)
    }

    /// Appends the text to `out`, skipping the subtrees named by `skip`.
    fn push_text(&self, skip: &[&str], out: &mut String) {
        for child in self.content() {
            match child {
                Child::Text(text) => out.push_str(text),
                Child::Element(el) if !skip.iter().any(|s| el.has_class(s)) => {
                    el.push_text(skip, out);
                }
                Child::Element(_) => {}
            }
        }
    }
}
