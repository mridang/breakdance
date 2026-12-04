//! The detail block of one method or attribute on a YARD page: its heading, docstring, tags and
//! source table.

use super::docstring::Docstring;
use super::element::Element;
use super::heading::Heading;
use super::member::Member;
use super::source_code::SourceCode;
use super::summary::Summary;
use super::tag_list::TagList;
use crate::languages::ruby::dump::{Access, Scope};

/// A `.method_details` block: the detail of one member, in the page's content.
#[derive(Clone, Copy)]
pub(crate) struct MemberDetails<'a>(Element<'a>);

impl<'a> MemberDetails<'a> {
    const HEADING: &'static str = "signature";
    const DOCSTRING: &'static str = "docstring";
    const TAGS: &'static str = "tags";
    const SOURCE: &'static str = "source_code";
    const ATTRIBUTES: &'static str = "attr_details";
    const PRIVATE_WORDS: [&'static str; 2] = ["private", "protected"];

    /// Wraps a detail block.
    pub(crate) fn new(block: Element<'a>) -> Self {
        Self(block)
    }

    /// The member the block documents, read against the page's summary. A block with no heading,
    /// or whose heading names nothing, documents no member.
    pub(crate) fn member(&self, summary: &Summary) -> Option<Member> {
        let heading = Heading::new(self.0.child(Self::HEADING)?);
        let name = heading.member_name()?;
        let listed = summary.listed(&heading.anchor());
        let class_method = heading.is_class_method();
        let mut m = Member {
            attr: self.is_attribute(),
            rest: heading.rest(&name),
            member: name,
            scope: if class_method {
                Scope::Class
            } else {
                Scope::Instance
            },
            sep: if class_method { "." } else { "#" },
            extras: heading.extras(),
            vis: None,
            deprecated: false,
            doc: None,
            tags: vec![],
            file: None,
            line: None,
            aliases: heading.aliases(),
        };
        let fallback = Self::PRIVATE_WORDS
            .into_iter()
            .find(|w| m.has(w))
            .and_then(Access::parse);
        m.vis = listed.visibility.or(fallback);
        let docstring = self.0.child(Self::DOCSTRING).map(Docstring::new);
        m.doc = docstring.and_then(|d| d.text());
        let mut tags = self
            .0
            .child(Self::TAGS)
            .map(|t| TagList::new(t).tags())
            .unwrap_or_default();
        if let Some(ds) = docstring {
            tags.extend(ds.notes());
        }
        m.deprecated =
            listed.deprecated || tags.iter().any(|t| t.tag.as_deref() == Some("deprecated"));
        let source = self
            .0
            .child(Self::SOURCE)
            .map(|t| SourceCode::new(t).location())
            .unwrap_or_default();
        m.file = source.file;
        m.line = source.line;
        m.tags = tags;
        Some(m)
    }

    /// True when the block is listed under the attributes of its page.
    fn is_attribute(&self) -> bool {
        self.0
            .parent()
            .and_then(|p| p.attr("id"))
            .is_some_and(|i| i.ends_with(Self::ATTRIBUTES))
    }
}
