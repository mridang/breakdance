//! One docblock tag element, rebuilt as the `@name type $var description` body that
//! `crate::languages::php::convert` parses.

use super::element::Element;
use crate::languages::php::convert::doc_tag::DocTag;

/// One `tag` element of a docblock.
pub(crate) struct Tag<'a> {
    element: &'a Element,
}

impl<'a> Tag<'a> {
    pub(crate) fn new(element: &'a Element) -> Self {
        Self { element }
    }

    /// The tag with its type, variable and description attributes joined in that order, leaving
    /// out the ones that are empty.
    pub(crate) fn doc_tag(&self) -> DocTag {
        let parts: Vec<&str> = [
            self.element.attr("type"),
            self.element.attr("variable"),
            self.element.attr("description"),
        ]
        .into_iter()
        .filter(|p| !p.is_empty())
        .collect();
        DocTag {
            name: self.element.attr("name").to_string(),
            body: parts.join(" "),
        }
    }
}
