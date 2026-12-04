//! What a text read leaves out of an element's text.

use super::node::Node;

/// The text a read leaves out: nothing, `where` clauses, or rustdoc's page chrome.
#[derive(Clone, Copy)]
pub(crate) enum Skip {
    Nothing,
    Where,
    Chrome,
}

impl Skip {
    /// True when the descendant is left out of the text.
    pub(super) fn skips(self, n: Node<'_>) -> bool {
        match self {
            Self::Nothing => false,
            Self::Where => n.has("where"),
            Self::Chrome => {
                ["where", "comment", "anchor", "rightside", "src", "since"]
                    .iter()
                    .any(|c| n.has(c))
                    || n.tag() == "button"
            }
        }
    }
}
