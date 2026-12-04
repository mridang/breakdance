//! The link table of one type page: link text to the uid it points at.

use std::collections::BTreeMap;

/// Link text (`Dictionary`) to uid, for every linked type on a page and the page's own type.
#[derive(Default)]
pub(crate) struct Links(BTreeMap<String, String>);

impl Links {
    /// Records the uid of a link text; the first link for a text wins.
    pub(crate) fn add(&mut self, text: String, uid: String) {
        self.0.entry(text).or_insert(uid);
    }

    /// The uid a link text resolves to, when a link on the page names it.
    pub(crate) fn get(&self, text: &str) -> Option<&str> {
        self.0.get(text).map(String::as_str)
    }
}
