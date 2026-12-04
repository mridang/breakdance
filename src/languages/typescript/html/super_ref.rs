//! One supertype as a page lists it: its relation, its text and the page ids its links name.

use super::element::Element;

/// One supertype: its relation, its text and the page names its links point at.
pub(crate) struct SuperRef {
    pub(crate) relation: String,
    pub(crate) text: String,
    pub(crate) targets: Vec<String>,
}

impl SuperRef {
    /// Reads one list item. A link's target is the page name in its `.html` address.
    pub(crate) fn read(relation: &str, li: Element) -> Self {
        let targets = li
            .select("a")
            .into_iter()
            .filter_map(|a| a.node().value().attr("href").map(str::to_string))
            .filter_map(|h| {
                h.rsplit('/')
                    .next()?
                    .strip_suffix(".html")
                    .map(str::to_string)
            })
            .collect();
        Self {
            relation: relation.into(),
            text: li.own_text(&["ul"]),
            targets,
        }
    }
}
