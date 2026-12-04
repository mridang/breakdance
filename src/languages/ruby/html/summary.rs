//! The summary lists at the top of a YARD page: one entry per member, keyed by its heading anchor.

use super::element::Element;
use super::listed::Listed;
use crate::languages::ruby::dump::Access;
use std::collections::BTreeMap;

/// The summary entries of a page, by heading anchor. A later entry for an anchor replaces an
/// earlier one.
pub(crate) struct Summary(BTreeMap<String, Listed>);

impl Summary {
    const ENTRIES: &'static str = "ul.summary > li";
    const LINK: &'static str = "a";
    const VISIBILITY: [&'static str; 3] = ["public", "protected", "private"];

    /// Reads the summary entries of the page's content.
    pub(crate) fn new(content: Element<'_>) -> Self {
        let mut out = BTreeMap::new();
        for li in content.all(Self::ENTRIES) {
            let Some(href) = li.first(Self::LINK).and_then(|a| a.attr("href")) else {
                continue;
            };
            let visibility = Self::VISIBILITY
                .into_iter()
                .find(|v| li.has_class(v))
                .and_then(Access::parse);
            let listed = Listed {
                visibility,
                deprecated: li.has_class("deprecated"),
            };
            out.insert(href.trim_start_matches('#').to_string(), listed);
        }
        Self(out)
    }

    /// What the summary lists under the anchor: nothing when the anchor has no entry.
    pub(crate) fn listed(&self, anchor: &str) -> Listed {
        self.0.get(anchor).copied().unwrap_or_default()
    }
}
