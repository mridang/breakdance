//! A group of members of a page: the elements a selector matches, the kind they get, and the record
//! each one is read with.

use super::member::Member;
use super::record::Record;
use crate::base::html::{Links, Node};
use scraper::Selector;

/// A section of members. Each element the selector matches is a member of the section's kind,
/// unless it lacks the field the section requires.
pub struct Section {
    /// The CSS selector of the member elements, matched against the whole page.
    select: &'static str,
    /// The kind every member of the section gets.
    kind: &'static str,
    /// The record each member element is read with.
    record: Record,
    /// The field a member must have a value for, or none when every element is a member.
    needs: Option<&'static str>,
}

impl Section {
    /// A section of the elements `select` matches, each read with `record` as a member of `kind`.
    pub const fn new(select: &'static str, kind: &'static str, record: Record) -> Self {
        Self {
            select,
            kind,
            record,
            needs: None,
        }
    }

    /// The same section, keeping only the members that have a value for `field`.
    pub const fn requiring(self, field: &'static str) -> Self {
        Self {
            needs: Some(field),
            ..self
        }
    }

    /// The selector of the member elements, parsed.
    pub fn selector(&self) -> Selector {
        Selector::parse(self.select).expect("static selector")
    }

    /// The member one element makes, or none when the section requires a field the element lacks.
    pub fn member(&self, el: Node<'_>, links: Option<&dyn Links>) -> Option<Member> {
        let values = self.record.read(el, links);
        let kept = self.needs.is_none_or(|field| values.get(field).is_some());
        kept.then(|| Member::new(self.kind, values))
    }
}

#[cfg(test)]
#[path = "section.test.rs"]
mod tests;
