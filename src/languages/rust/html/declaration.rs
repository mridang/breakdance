//! The declaration block of an item page: the code rustdoc prints for it, with its attribute lines
//! and where-clause.

use super::attribute::Attribute;
use super::node::{Node, Skip};

/// The `pre.item-decl code` of a page, when it has one.
#[derive(Clone, Copy)]
pub(crate) struct Declaration<'a>(Option<Node<'a>>);

impl<'a> Declaration<'a> {
    const CODE: &'static str = "pre.item-decl code";
    const ATTRIBUTE: &'static str = "div.code-attribute";

    /// The declaration of the page whose root is given.
    pub(crate) fn of(page: Node<'a>) -> Self {
        Self(page.first(Self::CODE))
    }

    /// The declaration's text without its where-clause, not normalised.
    pub(crate) fn raw(&self) -> String {
        self.0.map(|n| n.raw_text(Skip::Where)).unwrap_or_default()
    }

    /// The declaration's where-clause, normalised; empty when it has none.
    pub(crate) fn wheres(&self) -> String {
        self.0.map(Node::where_clause).unwrap_or_default()
    }

    /// The attribute lines above the declaration, in order.
    pub(crate) fn attributes(&self) -> Vec<Attribute> {
        let Some(code) = self.0 else {
            return vec![];
        };
        code.select(Self::ATTRIBUTE)
            .into_iter()
            .map(|a| a.text(Skip::Nothing))
            .map(|line| Attribute::parse(line.trim_start_matches("#[").trim_end_matches(']')))
            .collect()
    }
}
