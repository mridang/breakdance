//! A page spec: how to recognise a page, the fields of the type it documents, and its member
//! sections. Reading a page yields the type's values and every member in document order.

use super::member::Member;
use super::page_values::PageValues;
use super::record::Record;
use super::section::Section;
use crate::base::html::{Links, Node};
use scraper::Selector;

/// The spec of one type page. A page is read only when the `recognise` selector matches and every
/// field in `require` has a value; `linking` names links the same way fields read them.
pub struct PageSpec {
    /// A selector that must match somewhere on the page, or none to accept any page.
    recognise: Option<&'static str>,
    /// Fields of the type that must have a value for the page to be read.
    require: &'static [&'static str],
    /// The fields of the type the page documents, read from the whole page.
    own: Record,
    /// The sections of members, matched against every element of the page.
    sections: &'static [Section],
    /// The links the page's text names, or none when links are shown as written.
    links: Option<&'static dyn Links>,
}

impl PageSpec {
    /// A spec that reads the type's own record and the given sections, accepting any page.
    pub const fn new(own: Record, sections: &'static [Section]) -> Self {
        Self {
            recognise: None,
            require: &[],
            own,
            sections,
            links: None,
        }
    }

    /// The same spec, reading only pages where `css` matches.
    pub const fn recognised_by(self, css: &'static str) -> Self {
        Self {
            recognise: Some(css),
            ..self
        }
    }

    /// The same spec, reading only pages where each of the type's fields has a value.
    pub const fn requiring(self, fields: &'static [&'static str]) -> Self {
        Self {
            require: fields,
            ..self
        }
    }

    /// The same spec, naming the page's links with `links` wherever its fields read text.
    pub const fn linking(self, links: &'static dyn Links) -> Self {
        Self {
            links: Some(links),
            ..self
        }
    }

    /// The type's values and its members, or none when the page is not recognised or lacks a
    /// required field. Members come in document order, each with its section's kind.
    pub fn read(&self, page: Node<'_>) -> Option<PageValues> {
        if !self.recognise.is_none_or(|css| page.has(css)) {
            return None;
        }
        let own = self.own.read(page, self.links);
        let complete = self.require.iter().all(|field| own.get(field).is_some());
        complete.then(|| PageValues {
            own,
            members: self.members(page),
        })
    }

    /// Every member element of the page, in document order. An element that an earlier section
    /// selects is not read again by a later one.
    fn members(&self, page: Node<'_>) -> Vec<Member> {
        let sections: Vec<(Selector, &Section)> = self
            .sections
            .iter()
            .map(|section| (section.selector(), section))
            .collect();
        page.all("*")
            .into_iter()
            .filter_map(|el| {
                sections
                    .iter()
                    .find(|(selector, _)| selector.matches(&el.0))
                    .and_then(|(_, section)| section.member(el, self.links))
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "page_spec.test.rs"]
mod tests;
