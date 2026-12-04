//! The breadcrumb of a page: the names of the items above it, the module first.

use super::element::Element;

/// The breadcrumb items of one page.
pub(super) struct Breadcrumb<'a> {
    root: Element<'a>,
}

impl<'a> Breadcrumb<'a> {
    /// The links to the parent items.
    const ANCESTORS: &'static str = ".hierarchy-item a.parent";

    pub(super) fn new(root: Element<'a>) -> Self {
        Self { root }
    }

    /// The names of the parent items, outermost first.
    pub(super) fn ancestors(&self) -> Vec<String> {
        self.root
            .all(Self::ANCESTORS)
            .into_iter()
            .map(|e| e.text())
            .collect()
    }
}
