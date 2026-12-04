//! One item of a YARD tag list: its name, its types and its description.

use super::element::Element;
use crate::languages::ruby::dump::Tag;

/// An `li` of a tag section, under the tag `kind` (`param`, `return`, `raise` or `see`).
pub(crate) struct TagItem<'a> {
    kind: &'static str,
    li: Element<'a>,
}

impl<'a> TagItem<'a> {
    const TYPES: &'static str = ".type tt";
    const NAME: &'static str = "name";
    const INLINE: &'static str = "inline";
    const SEE: &'static str = "see";

    /// Wraps an item of the section `kind`.
    pub(crate) fn new(kind: &'static str, li: Element<'a>) -> Self {
        Self { kind, li }
    }

    /// The tag the item stands for. A `see` item's text is the whole item; any other item's text
    /// is its inline description.
    pub(crate) fn tag(&self) -> Tag {
        let types: Vec<String> = self.li.all(Self::TYPES).iter().map(|e| e.text()).collect();
        let description = if self.kind == Self::SEE {
            Some(self.li.text())
        } else {
            self.li.child(Self::INLINE).map(|e| e.text())
        };
        Tag {
            tag: Some(self.kind.into()),
            name: self.li.child(Self::NAME).map(|e| e.text()),
            types: (!types.is_empty()).then_some(types),
            text: description.filter(|s| !s.is_empty()),
        }
    }
}
