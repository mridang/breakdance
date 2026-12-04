//! The summary of a page or article: the docblock text the page shows as its summary.

use super::element::Element;

/// The `p.phpdocumentor-summary` element of a page or article, when it has one.
pub(crate) struct Summary<'a>(Option<Element<'a>>);

impl<'a> Summary<'a> {
    pub(crate) fn new(element: Option<Element<'a>>) -> Self {
        Self(element)
    }

    /// The summary as a docblock string, or `None` when the summary is missing or empty.
    pub(crate) fn doc_comment(&self) -> Option<String> {
        self.0
            .as_ref()
            .map(|e| e.text())
            .filter(|s| !s.is_empty())
            .map(|s| format!("/** {s} */"))
    }
}
