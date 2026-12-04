//! The value of one field in a YARD page's definition list: the names it lists, the first line of
//! its text, or the superclass it names.

use super::element::Element;

/// A `dd` value: `Inherits:`, `Includes:`, `Defined in:` and the like.
#[derive(Clone, Copy)]
pub(crate) struct Field<'a>(Element<'a>);

impl<'a> Field<'a> {
    const LINKS: &'static str = ".object_link";
    const SUPERCLASS: &'static str = ".inheritName";

    /// Wraps a `dd` element.
    pub(crate) fn new(value: Element<'a>) -> Self {
        Self(value)
    }

    /// The names listed: its object links, else its comma-separated text.
    pub(crate) fn names(&self) -> Vec<String> {
        let links: Vec<String> = self.0.all(Self::LINKS).iter().map(|e| e.text()).collect();
        if !links.is_empty() {
            return links;
        }
        self.0
            .text()
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect()
    }

    /// The first non-empty line of the value's text. Each run of text is split into lines on its
    /// own, as the page writes them.
    pub(crate) fn first_line(&self) -> Option<String> {
        self.0
            .text_pieces()
            .into_iter()
            .flat_map(str::lines)
            .map(str::trim)
            .find(|l| !l.is_empty())
            .map(String::from)
    }

    /// The superclass the value names, when it names one.
    pub(crate) fn inherit_name(&self) -> Option<String> {
        self.0.first(Self::SUPERCLASS).map(|e| e.text())
    }
}
