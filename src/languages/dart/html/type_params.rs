//! The type parameters a heading or a member's signature declares.

use super::node::Node;
use crate::languages::dart::package::TypeParam;

impl TypeParam {
    /// The type parameters under `scope`, a CSS selector run from the node. A bound names its own
    /// type parameters inside the outer span, so those are not new ones.
    pub(crate) fn read_in(scope: &Node<'_>, css: &str) -> Vec<TypeParam> {
        scope
            .select(css)
            .into_iter()
            .filter(|p| !p.has_ancestor_class("type-parameter"))
            .map(|p| {
                let t = p.read();
                match t.split_once(" extends ") {
                    Some((n, b)) => TypeParam {
                        name: n.to_string(),
                        bound: Some(b.to_string()),
                    },
                    None => TypeParam {
                        name: t,
                        bound: None,
                    },
                }
            })
            .collect()
    }
}
