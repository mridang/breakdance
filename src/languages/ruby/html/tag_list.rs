//! The tag sections of a YARD page: parameters, returns, raises, see-also and examples.

use super::element::Element;
use super::example::Example;
use super::tag_item::TagItem;
use crate::languages::ruby::dump::Tag;

/// A `div.tags` element: the tag sections of an object's documentation.
#[derive(Clone, Copy)]
pub(crate) struct TagList<'a>(Element<'a>);

impl<'a> TagList<'a> {
    const EXAMPLES: &'static str = "examples";
    const SECTIONS: [&'static str; 4] = ["param", "return", "raise", "see"];
    const LIST: &'static str = "ul";
    const CODE: &'static str = "pre";

    /// Wraps a `div.tags` element.
    pub(crate) fn new(tags: Element<'a>) -> Self {
        Self(tags)
    }

    /// Every tag in the section list, in document order. An examples section gives one tag per
    /// code block; a list section gives one tag per item of a known kind.
    pub(crate) fn tags(&self) -> Vec<Tag> {
        let mut out = vec![];
        for section in self.0.children() {
            if section.has_class(Self::EXAMPLES) {
                out.extend(
                    section
                        .all(Self::CODE)
                        .into_iter()
                        .map(|pre| Example::new(pre).tag()),
                );
                continue;
            }
            let kind = Self::SECTIONS.into_iter().find(|t| section.has_class(t));
            if let (Some(kind), Self::LIST) = (kind, section.tag()) {
                out.extend(
                    section
                        .children()
                        .into_iter()
                        .map(|li| TagItem::new(kind, li).tag()),
                );
            }
        }
        out
    }
}
