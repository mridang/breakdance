//! A definition list in the box at the top of a YARD page: a `dt` label followed by its `dd` value.

use super::element::Element;
use super::field::Field;

/// One `dl` of the page: its terms and their values.
#[derive(Clone, Copy)]
pub(crate) struct DefinitionList<'a>(Element<'a>);

impl<'a> DefinitionList<'a> {
    const TERM: &'static str = "dt";

    /// Wraps a `dl` element.
    pub(crate) fn new(list: Element<'a>) -> Self {
        Self(list)
    }

    /// The value that follows the term `label`, or none when the list has no such term.
    pub(crate) fn value_of(&self, label: &str) -> Option<Field<'a>> {
        let items = self.0.children();
        let at = items
            .iter()
            .position(|dt| dt.tag() == Self::TERM && dt.text() == label)?;
        items.get(at + 1).copied().map(Field::new)
    }
}
