//! The doc comment of one declaration: its text, deprecation, annotations and `@internal` flag.

use super::element::Element;
use super::labels::Labels;
use crate::model::Deprecation;

/// Parsed doc comment of one declaration or member.
#[derive(Default, Clone)]
pub(crate) struct DocText {
    pub(crate) docs: Option<String>,
    pub(crate) deprecated: Option<Deprecation>,
    pub(crate) internal: bool,
    pub(crate) annotations: Vec<String>,
}

impl DocText {
    /// Reads comment blocks. `labels` are the modifier labels printed with the declaration: next
    /// to a member's description, or in a page title.
    pub(crate) fn read(blocks: &[Element], labels: &Labels) -> Self {
        let mut doc = Self::default();
        let mut parts = vec![];
        for block in blocks {
            for child in block.children() {
                if child.has_class("tsd-tag-deprecated") {
                    doc.deprecated = Some(Deprecation {
                        message: child.one("p").map(|e| e.text()).filter(|m| !m.is_empty()),
                        since: None,
                        for_removal: false,
                    });
                } else if !child
                    .node()
                    .value()
                    .classes()
                    .any(|k| k.starts_with("tsd-tag"))
                {
                    let text = child.text();
                    if !text.is_empty() {
                        parts.push(text);
                    }
                }
            }
        }
        if !parts.is_empty() {
            doc.docs = Some(parts.join("\n\n"));
        }
        doc.annotations = labels.annotations();
        doc.internal = doc.annotations.iter().any(|a| a == "@internal");
        doc
    }
}
