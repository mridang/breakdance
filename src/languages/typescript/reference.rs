//! The re-exports and renamed exports of a TypeDoc page. TypeDoc lists a declaration exported under
//! another name as a reference: `name → Target`, with the target linked, in the page's member
//! summaries.

use crate::base::html::{Node, Page};

/// One exported name that a page lists as a reference to a declaration of the same package.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Reference {
    /// The name the declaration is exported under.
    pub(crate) name: String,
    /// The name of the declaration it refers to, which is the text of its link.
    pub(crate) target: String,
}

impl Reference {
    /// Every reference a page lists, in page order. A page without any gives none.
    pub(crate) fn read_all(text: &str) -> Vec<Self> {
        let html = Page::parse(text);
        Node(html.root())
            .all("dt.tsd-member-summary")
            .into_iter()
            .filter_map(Self::read)
            .collect()
    }

    /// One member summary as a reference: its name, then the arrow, then the linked target. A
    /// summary without the arrow is a declaration, not a reference.
    fn read(entry: Node<'_>) -> Option<Self> {
        let summary = entry.first("span.tsd-member-summary-name")?;
        let spans = summary.children_matching("span");
        match spans.as_slice() {
            [name, arrow] if arrow.text().trim() == "→" => Some(Self {
                name: name.text().trim().to_string(),
                target: summary.child("a")?.text().trim().to_string(),
            }),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "reference.test.rs"]
mod tests;
