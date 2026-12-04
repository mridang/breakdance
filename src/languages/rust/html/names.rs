//! The links of one rendered page: each linked item's text, resolved to its origin and path.

use super::node::{Node, Skip};
use crate::model::Origin;
use std::collections::HashMap;

/// Where a resolved name points: its origin and, when known, its public path.
#[derive(Clone)]
pub(crate) struct Resolved {
    pub(crate) origin: Origin,
    pub(crate) target: Option<String>,
}

impl Resolved {
    /// The origin of a path: the analysed crate, the standard library, or another crate.
    pub(crate) fn of_path(path: &str, krate: &str) -> Self {
        let first = path.split("::").next().unwrap_or(path);
        let origin = if first == krate {
            Origin::Internal
        } else if Names::STD_CRATES.contains(&first) {
            Origin::Builtin
        } else {
            Origin::External
        };
        Self {
            origin,
            target: Some(path.to_string()),
        }
    }
}

/// The documented items a page links to, keyed by the text of the link.
pub(crate) struct Names(HashMap<String, Resolved>);

impl Names {
    /// Kind words rustdoc puts in the `title` of a link to an item.
    const LINK_KINDS: &'static [&'static str] = &[
        "struct",
        "enum",
        "union",
        "trait",
        "traitalias",
        "fn",
        "type",
        "constant",
        "static",
        "macro",
        "derive",
        "attr",
        "mod",
        "primitive",
    ];
    pub(crate) const STD_CRATES: &'static [&'static str] =
        &["std", "core", "alloc", "proc_macro", "test"];

    /// The links of a page's root element, the first link of each text winning.
    pub(crate) fn of(root: Node<'_>, krate: &str) -> Self {
        let mut map = HashMap::new();
        for a in root.select("a[title]") {
            let title = a.attr("title");
            let Some((kind, path)) = title.split_once(' ') else {
                continue;
            };
            if !Self::LINK_KINDS.contains(&kind) {
                continue;
            }
            let text = a.text(Skip::Nothing);
            if text.is_empty() || map.contains_key(&text) {
                continue;
            }
            map.insert(text, Resolved::of_path(path, krate));
        }
        Self(map)
    }

    pub(crate) fn get(&self, name: &str) -> Option<&Resolved> {
        self.0.get(name)
    }
}
