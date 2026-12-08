//! The module pages and the tree they form. Every module entry is placed under its dotted path,
//! with module stubs for the ancestors no page holds. The tree is built by folding the placements,
//! so no step changes a value it was given.

use super::dialect::PyDialect;
use crate::base::html::Entry;
use crate::languages::python::model::{Object, Place, PySig};
use anyhow::{Result, ensure};
use std::collections::BTreeMap;

/// The module pages the inputs hold, read into the objects they name.
pub(super) struct ModulePages<'a>(pub(super) &'a [&'a str]);

impl ModulePages<'_> {
    /// The module objects of the pages, keyed by their top-level name, each object placed where
    /// the pages' source blocks say. Pages that hold no module object are skipped by the
    /// placement, so the pages may hold anything else as well.
    pub(super) fn read(self) -> Result<BTreeMap<String, Object>> {
        ensure!(!self.0.is_empty(), "no python HTML pages given");
        let places: BTreeMap<String, Place> = self
            .0
            .iter()
            .flat_map(|text| PyDialect::read_places(text))
            .collect();
        let entries = self
            .0
            .iter()
            .map(|text| PyDialect::read_page(text))
            .collect::<Result<Vec<_>>>()?;
        let roots = entries
            .into_iter()
            .flatten()
            .filter(|e| e.kind == "module")
            .fold(Tree(vec![]), |tree, item| tree.place(item));
        ensure!(
            !roots.0.is_empty(),
            "no mkdocstrings-python module pages among the inputs (div.doc-object.doc-module)"
        );
        roots.objects(&places)
    }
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
