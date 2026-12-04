//! The prose of a page: its abstract and its body paragraphs.

use super::element::Element;

/// The prose of one page.
pub(super) struct Prose<'a> {
    root: Element<'a>,
}

impl<'a> Prose<'a> {
    /// The abstract of the page.
    const ABSTRACT: &'static str = ".abstract";
    /// The body paragraphs.
    const PARAGRAPH: &'static str = ".primary-content .content p";
    /// The containers whose paragraphs are not part of the prose.
    const SKIPPED: &'static [&'static str] = &["dl", "aside"];

    pub(super) fn new(root: Element<'a>) -> Self {
        Self { root }
    }

    /// The abstract and the body paragraphs, one per line. Paragraphs inside a list or an aside
    /// are left out, and empty ones are dropped.
    pub(super) fn docs(&self) -> String {
        let mut docs: Vec<String> = self
            .root
            .first(Self::ABSTRACT)
            .map(|e| e.text())
            .into_iter()
            .collect();
        for p in self.root.all(Self::PARAGRAPH) {
            if !p.is_inside(Self::SKIPPED) {
                docs.push(p.text());
            }
        }
        docs.iter()
            .filter(|d| !d.is_empty())
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    }
}
