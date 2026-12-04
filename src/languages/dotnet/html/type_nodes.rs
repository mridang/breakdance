//! The namespace-level type entries as raw nodes, each nested under the type that encloses it.

use super::sig::Item;
use super::type_node::TypeNode;
use crate::languages::dotnet::raw::node::Node;
use crate::model::Unresolved;

/// The type entries of every page, in page order.
pub(crate) struct TypeNodes<'a> {
    items: &'a [Item],
}

impl<'a> TypeNodes<'a> {
    pub(crate) fn new(items: &'a [Item]) -> Self {
        Self { items }
    }

    /// One raw node per type, with the members and unresolved sections it reports.
    pub(crate) fn convert(&self) -> (Vec<Node>, Vec<Unresolved>) {
        let uids: Vec<&str> = self.items.iter().map(|p| p.path.as_str()).collect();
        let mut out = vec![];
        let mut unresolved = vec![];
        for p in self.items {
            let node = TypeNode {
                item: p,
                parent: enclosing(&p.path, &uids),
            };
            out.push(node.node(&mut unresolved));
        }
        (out, unresolved)
    }
}

/// The longest uid that the path is nested under, separated by a dot.
fn enclosing(path: &str, uids: &[&str]) -> Option<String> {
    uids.iter()
        .copied()
        .filter(|u| {
            path.len() > u.len() && path.starts_with(*u) && path[u.len()..].starts_with('.')
        })
        .max_by_key(|u| u.len())
        .map(str::to_string)
}
