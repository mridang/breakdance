//! A note inside a docstring: YARD's deprecation, private API and `@note` markers.

use super::element::Element;
use crate::languages::ruby::dump::Tag;

/// One `.note` element. Its class says which marker it is.
#[derive(Clone, Copy)]
pub(crate) struct Note<'a>(Element<'a>);

impl<'a> Note<'a> {
    const INLINE: &'static str = ".inline";

    /// Wraps a note element.
    pub(crate) fn new(note: Element<'a>) -> Self {
        Self(note)
    }

    /// The tag the note stands for: `deprecated` with its text, `api` for a private note, or
    /// `note` with its text. Any other note is none.
    pub(crate) fn tag(&self) -> Option<Tag> {
        if self.0.has_class("deprecated") {
            Some(Tag {
                tag: Some("deprecated".into()),
                text: self.inline(),
                ..Default::default()
            })
        } else if self.0.has_class("private") {
            Some(Tag {
                tag: Some("api".into()),
                text: Some("private".into()),
                ..Default::default()
            })
        } else if self.0.has_class("notetag") {
            Some(Tag {
                tag: Some("note".into()),
                text: self.inline(),
                ..Default::default()
            })
        } else {
            None
        }
    }

    /// The note's inline text, when it is not empty.
    fn inline(&self) -> Option<String> {
        self.0
            .first(Self::INLINE)
            .map(|e| e.text())
            .filter(|s| !s.is_empty())
    }
}
