//! The docs of a declaration's section: its description blocks, deprecation and notes.

use super::block::Block;
use super::docs::Docs;
use super::node::Node;
use super::notes::Notes;
use crate::base::html::collapse_whitespace;

/// The section a declaration's docs sit in: a type's description or a member's detail.
#[derive(Clone, Copy)]
pub(crate) struct DocSection<'a>(Node<'a>);

impl<'a> DocSection<'a> {
    /// Description and deprecation blocks. Members keep the deprecation in
    /// `div.deprecation-block`; types and summaries keep it in `div.block`.
    const BLOCKS: &'static str = "div.block, div.deprecation-block";
    const DEPRECATED: &'static str = "span.deprecated-label";
    const NOTES: &'static str = "dl.notes";

    pub(crate) fn new(node: Node<'a>) -> Self {
        Self(node)
    }

    /// Reads the deprecation, description and notes of the section.
    pub(crate) fn docs(self) -> Docs {
        let mut docs = Docs::default();
        for node in self.0.all(Self::BLOCKS) {
            let block = Block::new(node);
            match node.first(Self::DEPRECATED) {
                Some(label) => {
                    docs.deprecated = true;
                    let whole = collapse_whitespace(&block.text());
                    let label = label.text();
                    let msg = whole.strip_prefix(label.as_str()).unwrap_or(&whole);
                    docs.message = Some(msg.trim().to_string());
                }
                None if docs.text.is_none() => docs.text = Some(block.text()),
                None => {}
            }
        }
        for dl in self.0.all(Self::NOTES) {
            Notes::new(dl).apply(&mut docs);
        }
        docs
    }
}
