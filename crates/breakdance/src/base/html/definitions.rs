//! The terms of a definition list: each `dt` label with the `dd` values that follow it.

use super::node::Node;

impl<'a> Node<'a> {
    /// The terms of a `dl`, each with its collapsed label and the `dd` elements that follow it up
    /// to the next term. Elements before the first term are left out.
    pub fn definitions(self) -> Vec<(String, Vec<Node<'a>>)> {
        groups(&self.children())
    }
}

/// Groups the items of a definition list, one group per `dt` term in order.
fn groups<'a>(items: &[Node<'a>]) -> Vec<(String, Vec<Node<'a>>)> {
    match items.split_first() {
        None => vec![],
        Some((term, rest)) if term.tag() == "dt" => {
            let cut = rest
                .iter()
                .position(|n| n.tag() == "dt")
                .unwrap_or(rest.len());
            let values = rest[..cut]
                .iter()
                .filter(|n| n.tag() == "dd")
                .copied()
                .collect();
            std::iter::once((term.text(), values))
                .chain(groups(&rest[cut..]))
                .collect()
        }
        Some((_, rest)) => groups(rest),
    }
}

#[cfg(test)]
#[path = "definitions.test.rs"]
mod tests;
