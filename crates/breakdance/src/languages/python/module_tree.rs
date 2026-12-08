//! The module tree the module pages of any docs generator form. Every module entry is placed under
//! its dotted path, with module stubs for the ancestors no page holds, and the typed objects are
//! built from the tree. The tree is built by folding the placements, so no step changes a value it
//! was given.

use super::model::{Object, Place, PySig};
use crate::base::html::Entry;
use anyhow::Result;
use std::collections::BTreeMap;

/// The typed objects of the module entries a set of pages read, keyed by their top-level name, each
/// placed by `places`. A module that is a submodule of another is placed under it. A name held
/// twice keeps the later entry.
pub(super) fn objects(
    modules: Vec<Entry<PySig>>,
    places: &BTreeMap<String, Place>,
) -> Result<BTreeMap<String, Object>> {
    modules
        .into_iter()
        .fold(Tree(vec![]), |tree, item| tree.place(item))
        .objects(places)
}

/// The module entries placed in a tree, one level of it at a time.
struct Tree(Vec<Entry<PySig>>);

impl Tree {
    /// This tree with a module entry placed at its dotted path.
    fn place(self, item: Entry<PySig>) -> Self {
        let path = item.path.clone();
        let segs: Vec<&str> = path.split('.').collect();
        self.place_at(&segs, item)
    }

    /// This level with `item` placed at the path `segs`. A missing ancestor gets a module stub,
    /// and the entry at the last segment is replaced by `item`.
    fn place_at(self, segs: &[&str], item: Entry<PySig>) -> Self {
        let Some((seg, rest)) = segs.split_first() else {
            return self;
        };
        let (level, at) = match self.0.iter().rposition(|e| e.name == *seg) {
            Some(i) => (self, i),
            None => {
                let at = self.0.len();
                (
                    Tree(self.0.into_iter().chain([Self::stub(seg)]).collect()),
                    at,
                )
            }
        };
        let (out, _) = level.0.into_iter().enumerate().fold(
            (Vec::new(), Some(item)),
            |(out, pending), (i, e)| match pending {
                Some(item) if i == at => (
                    out.into_iter()
                        .chain([Self::merged(e, rest, item)])
                        .collect(),
                    None,
                ),
                pending => (out.into_iter().chain([e]).collect(), pending),
            },
        );
        Tree(out)
    }

    /// The entry that takes the place of `slot` for the path `rest`. With no segments left, `item`
    /// replaces the slot and keeps the members the slot held that `item` does not name. Otherwise
    /// the slot stays and `item` is placed among its members.
    fn merged(slot: Entry<PySig>, rest: &[&str], item: Entry<PySig>) -> Entry<PySig> {
        if rest.is_empty() {
            let members = slot.members.into_iter().fold(item.members, |acc, child| {
                if acc.iter().any(|m| m.name == child.name) {
                    acc
                } else {
                    acc.into_iter().chain([child]).collect()
                }
            });
            Entry { members, ..item }
        } else {
            Entry {
                members: Tree(slot.members).place_at(rest, item).0,
                ..slot
            }
        }
    }

    /// A module stub for an ancestor no page holds.
    fn stub(name: &str) -> Entry<PySig> {
        Entry::new("module", name.to_string(), vec![], PySig::default())
    }

    /// The typed objects of the top-level entries, keyed by their names, each placed by `places`.
    /// A name held twice keeps the later entry.
    fn objects(&self, places: &BTreeMap<String, Place>) -> Result<BTreeMap<String, Object>> {
        let named: BTreeMap<&str, &Entry<PySig>> =
            self.0.iter().map(|e| (e.name.as_str(), e)).collect();
        named
            .into_iter()
            .map(|(n, e)| Ok((n.to_string(), Object::from_entry(e, n, None, places)?)))
            .collect()
    }
}
