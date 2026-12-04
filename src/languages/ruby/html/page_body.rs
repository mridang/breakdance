//! The body of a YARD class or module page: its summary, constants, methods and attributes, its
//! overview and tags, and the fields of its definition lists.

use super::constant::Constant;
use super::constant_list::ConstantList;
use super::definition_list::DefinitionList;
use super::docstring::Docstring;
use super::element::Element;
use super::field::Field;
use super::member::Member;
use super::member_details::MemberDetails;
use super::summary::Summary;
use super::tag_list::TagList;
use crate::languages::ruby::dump::Tag;

/// The content element of a page, which holds every member and field the page lists.
#[derive(Clone, Copy)]
pub(crate) struct PageBody<'a>(Element<'a>);

impl<'a> PageBody<'a> {
    const DEFINITIONS: &'static str = "dl";
    const CONSTANTS: &'static str = "dl.constants";
    const METHODS: &'static str = ".method_details";
    const OVERVIEW: &'static str = "docstring";
    const TAGS: &'static str = "tags";

    /// Wraps the page's content element.
    pub(crate) fn new(content: Element<'a>) -> Self {
        Self(content)
    }

    /// The summary entries of the page.
    pub(crate) fn summary(&self) -> Summary {
        Summary::new(self.0)
    }

    /// The constants of the page, in document order.
    pub(crate) fn constants(&self) -> Vec<Constant> {
        self.0
            .all(Self::CONSTANTS)
            .into_iter()
            .flat_map(|dl| ConstantList::new(dl).constants())
            .collect()
    }

    /// The methods and attributes of the page, in document order. A block with no heading name
    /// is skipped.
    pub(crate) fn methods(&self, summary: &Summary) -> Vec<Member> {
        self.0
            .all(Self::METHODS)
            .into_iter()
            .filter_map(|d| MemberDetails::new(d).member(summary))
            .collect()
    }

    /// The overview docstring: a direct child of the content.
    pub(crate) fn overview(&self) -> Option<Docstring<'a>> {
        self.0.child(Self::OVERVIEW).map(Docstring::new)
    }

    /// The tag sections that follow the overview.
    pub(crate) fn tags(&self) -> Vec<Tag> {
        self.0
            .child(Self::TAGS)
            .map(|t| TagList::new(t).tags())
            .unwrap_or_default()
    }

    /// The names listed under the field `label`, or none when the page has no such field.
    pub(crate) fn names(&self, label: &str) -> Vec<String> {
        self.field(label).map(|dd| dd.names()).unwrap_or_default()
    }

    /// The value of the field `label` in the page's definition lists: the `dd` after its `dt`.
    pub(crate) fn field(&self, label: &str) -> Option<Field<'a>> {
        self.0
            .all(Self::DEFINITIONS)
            .into_iter()
            .find_map(|dl| DefinitionList::new(dl).value_of(label))
    }
}
