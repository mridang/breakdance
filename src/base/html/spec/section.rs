//! A group of members of a page: the elements a selector matches, the kind they get, the record
//! each one is read with, and the child sections nested under each member.

use super::member::Member;
use super::record::Record;
use crate::base::html::{Links, Node};
use scraper::Selector;

/// How the child sections of a member are found under it. Each way is opt-in per section.
#[derive(Clone, Copy)]
pub enum Nesting {
    /// Children are the matching elements inside the member's element. A matching element that
    /// is itself a child takes its own descendants, so none is read twice.
    Contained,
    /// Children follow a heading member: the matching elements after it, up to the next heading of
    /// the same or a higher level. Only a heading member has children this way; any other member
    /// has none. Used by Python-like and Markdown-like pages, where an `h3` under an `h2` nests.
    Heading,
    /// Children are the matching elements inside the member's nearest ancestor that the selector
    /// matches; a member with no such ancestor has none. Used where a page wraps a heading and the
    /// items it introduces in one element, as rustdoc wraps an impl block in a `details`.
    Enclosing(&'static str),
}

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
    /// The child sections nested under each member, tried in order. Empty for a flat section.
    children: &'static [Section],
    /// How the child sections are found under a member.
    nesting: Nesting,
}

impl Section {
    /// A section of the elements `select` matches, each read with `record` as a member of `kind`.
    pub const fn new(select: &'static str, kind: &'static str, record: Record) -> Self {
        Self {
            select,
            kind,
            record,
            needs: None,
            children: &[],
            nesting: Nesting::Contained,
        }
    }

    /// The same section, keeping only the members that have a value for `field`.
    pub const fn requiring(self, field: &'static str) -> Self {
        Self {
            needs: Some(field),
            ..self
        }
    }

    /// The same section, with `children` nested under each member by DOM containment: a child is a
    /// matching element inside the member's element.
    pub const fn nested(self, children: &'static [Section]) -> Self {
        Self {
            children,
            nesting: Nesting::Contained,
            ..self
        }
    }

    /// The same section, with `children` nested under each heading member by heading level: a child
    /// is a matching element after the heading, before the next heading of the same or a higher
    /// level.
    pub const fn nested_by_heading(self, children: &'static [Section]) -> Self {
        Self {
            children,
            nesting: Nesting::Heading,
            ..self
        }
    }

    /// The same section, with `children` nested under each member by containment in the member's
    /// nearest ancestor that `ancestor` matches, rather than in the member itself.
    pub const fn nested_in(self, ancestor: &'static str, children: &'static [Section]) -> Self {
        Self {
            children,
            nesting: Nesting::Enclosing(ancestor),
            ..self
        }
    }

    /// The selector of the member elements, parsed.
    pub fn selector(&self) -> Selector {
        Selector::parse(self.select).expect("static selector")
    }

    /// The member one element makes, or none when the section requires a field the element lacks.
    /// The member carries the children nested under the element.
    pub fn member(&self, el: Node<'_>, links: Option<&dyn Links>) -> Option<Member> {
        let values = self.record.read(el, links);
        let kept = self.needs.is_none_or(|field| values.get(field).is_some());
        kept.then(|| Member::new(self.kind, values).with_children(self.nested_members(el, links)))
    }

    /// The child members nested under a member element, in document order, found the way the
    /// section's nesting says. Empty when the section has no children.
    fn nested_members(&self, el: Node<'_>, links: Option<&dyn Links>) -> Vec<Member> {
        if self.children.is_empty() {
            return vec![];
        }
        match self.nesting {
            Nesting::Contained => self.claimed(el.children(), links),
            Nesting::Heading => match Self::heading_level(el) {
                Some(level) => {
                    let scope = el
                        .next_siblings()
                        .into_iter()
                        .take_while(|sibling| !Self::closes(*sibling, level))
                        .collect();
                    self.claimed(scope, links)
                }
                None => vec![],
            },
            Nesting::Enclosing(css) => {
                let selector = Selector::parse(css).expect("static selector");
                el.ancestors()
                    .into_iter()
                    .find(|ancestor| selector.matches(&ancestor.0))
                    .map(|ancestor| self.claimed(ancestor.children(), links))
                    .unwrap_or_default()
            }
        }
    }

    /// The members the child sections make of the nodes, in order. A node that a child section
    /// selects becomes a member, and its subtree is left to that member; any other node is searched
    /// in turn for the nodes beneath it.
    fn claimed(&self, nodes: Vec<Node<'_>>, links: Option<&dyn Links>) -> Vec<Member> {
        nodes
            .into_iter()
            .flat_map(|node| {
                match self
                    .children
                    .iter()
                    .find(|child| child.selector().matches(&node.0))
                {
                    Some(child) => child.member(node, links).into_iter().collect(),
                    None => self.claimed(node.children(), links),
                }
            })
            .collect()
    }

    /// The level of a heading element, from `h1` to `h6`, or none for any other element.
    fn heading_level(el: Node<'_>) -> Option<u8> {
        el.tag()
            .strip_prefix('h')?
            .parse::<u8>()
            .ok()
            .filter(|level| (1..=6).contains(level))
    }

    /// Whether a sibling is a heading of the given level or a higher one, which ends the children.
    fn closes(sibling: Node<'_>, level: u8) -> bool {
        Self::heading_level(sibling).is_some_and(|found| found <= level)
    }
}

#[cfg(test)]
#[path = "section.test.rs"]
mod tests;
