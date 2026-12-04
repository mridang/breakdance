//! One `@example` code block of a YARD page.

use super::element::Element;
use crate::languages::ruby::dump::Tag;

/// A `pre` code block in the examples section.
#[derive(Clone, Copy)]
pub(crate) struct Example<'a>(Element<'a>);

impl<'a> Example<'a> {
    /// Wraps a code block.
    pub(crate) fn new(pre: Element<'a>) -> Self {
        Self(pre)
    }

    /// The block as an `example` tag, its text trimmed and kept as written.
    pub(crate) fn tag(&self) -> Tag {
        Tag {
            tag: Some("example".into()),
            text: Some(self.0.raw_text().trim().to_string()),
            ..Default::default()
        }
    }
}
