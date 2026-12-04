//! The declaration of a page: the tokens of its rendered code, read into fragments.

use super::element::{Child, Element};
use super::fragment::FragmentKind;
use crate::languages::swift::dump::Frag;

/// The declaration tokens of one page.
pub(super) struct Declaration {
    fragments: Vec<Frag>,
}

impl Declaration {
    /// The rendered code of the declaration section.
    const CODE: &'static str = "section.declaration pre.source code";

    /// The declaration of a page, or an empty one when the page has no declaration.
    pub(super) fn read(root: Element) -> Self {
        let mut fragments = Vec::new();
        if let Some(code) = root.first(Self::CODE) {
            Self::gather(code, &mut fragments);
        }
        Self { fragments }
    }

    /// Appends the tokens under an element. Text outside any token class is plain text, and
    /// wrapping elements are walked through.
    fn gather(node: Element, out: &mut Vec<Frag>) {
        for child in node.children() {
            match child {
                Child::Text(text) => out.extend(FragmentKind::Text.fragment(&text)),
                Child::Element(el) => match FragmentKind::of_class(el.class()) {
                    Some(kind) => out.extend(kind.fragment(&el.raw_text())),
                    None => Self::gather(el, out),
                },
            }
        }
    }

    /// The tokens of the declaration.
    pub(super) fn fragments(&self) -> &[Frag] {
        &self.fragments
    }

    /// The declaration tokens, consumed.
    pub(super) fn into_fragments(self) -> Vec<Frag> {
        self.fragments
    }

    /// The spellings of the tokens joined into the declaration text.
    pub(super) fn text(&self) -> String {
        self.fragments.iter().map(|f| f.spelling.as_str()).collect()
    }

    /// Whether the declaration text has the word, as a whole whitespace-separated word.
    pub(super) fn has_word(&self, word: &str) -> bool {
        self.text().split_whitespace().any(|w| w == word)
    }
}
