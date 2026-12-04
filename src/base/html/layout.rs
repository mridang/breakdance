//! The declarative layout of one documented-object page: the selectors and class names a dialect
//! reads its objects from. The shared reader walks any page that follows it.

use super::text::has_class;
use scraper::ElementRef;

/// Where a dialect's documented objects sit in a rendered page. Selectors are CSS, `contents` is a
/// class name, and `kinds` maps each object class to the kind the reader reports.
#[derive(Clone, Copy)]
pub struct Layout {
    /// CSS selector for one documented object.
    pub object: &'static str,
    /// Object class names and the kind each one reads as, in priority order.
    pub kinds: &'static [(&'static str, &'static str)],
    /// Kinds whose path is the id of a direct child matching the selector, before the heading.
    pub anchors: &'static [(&'static str, &'static str)],
    /// Selector for the heading, a direct child of the object, whose id is the object path.
    pub heading: &'static str,
    /// Selector for the signature text, inside the heading.
    pub signature: &'static str,
    /// Selector for label badges, inside the heading.
    pub labels: &'static str,
    /// Class name of the body that holds the docstring, bases and members.
    pub contents: &'static str,
    /// Selector for body children that hold no docstring text.
    pub docs_skip: &'static str,
    /// Selector for base-class text, read only where it is not inside a nested object.
    pub bases: &'static str,
    /// Kinds whose child objects are read as members.
    pub nests_in: &'static [&'static str],
}

impl Layout {
    /// The kind of the first object class, in priority order, that the element carries.
    pub fn kind_of(&self, el: &ElementRef<'_>) -> Option<&'static str> {
        self.kinds
            .iter()
            .find(|(class, _)| has_class(el, class))
            .map(|(_, kind)| *kind)
    }
}

#[cfg(test)]
#[path = "layout.test.rs"]
mod tests;
