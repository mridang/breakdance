//! The reads every page shares: its docstring, its item-level text, and the entry of a page that
//! has no object of its own.

use super::head::Head;
use super::node::{Node, Skip};
use super::rust_sig::RustSig;
use crate::base::html::{Entry, collapse_whitespace};

impl<'a> Head<'a> {
    const DOCS: &'static str = "details.top-doc .docblock";

    /// The entry of a page the reader has no object for: it names the page and carries its
    /// version, and yields no symbol.
    pub(crate) fn bare_entry(&self) -> Entry<RustSig> {
        let path = format!("{}::{}", self.module, self.name);
        let mut e = Entry::new("other", path, vec![], RustSig::default());
        e.name = self.name.clone();
        e.sig.notes.version = self.version();
        e
    }

    /// The page's own docstring.
    pub(crate) fn docs(&self) -> Option<String> {
        self.node.first(Self::DOCS).map(|d| d.text(Skip::Nothing))
    }

    /// The first match of the selector that belongs to the item itself, not to a member.
    pub(crate) fn item_level(&self, css: &str) -> Option<Node<'a>> {
        self.node.select(css).into_iter().find(|e| !e.in_member())
    }

    /// The text of the item-level element that the selector names, whitespace collapsed.
    pub(crate) fn item_text(&self, css: &str) -> Option<String> {
        self.item_level(css)
            .map(|e| collapse_whitespace(&e.raw_text(Skip::Nothing)))
    }
}
