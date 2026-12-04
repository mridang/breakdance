//! The module tree the pages form: every entry placed under its dotted path, with module stubs
//! for the ancestors no page holds.

use super::object::Object;
use super::py_sig::PySig;
use crate::base::html::Entry;
use anyhow::Result;
use std::collections::BTreeMap;

/// The top-level entries the pages placed, nested by their dotted paths.
#[derive(Default)]
pub(super) struct Tree {
    roots: Vec<Entry<PySig>>,
}

impl Tree {
    pub(super) fn is_empty(&self) -> bool {
        self.roots.is_empty()
    }

    /// Puts `item` at its dotted path, creating module stubs for the path's ancestors. A module
    /// read from its own page keeps the members a sibling page already placed under it.
    pub(super) fn place(&mut self, item: Entry<PySig>) {
        let path = item.path.clone();
        let segs: Vec<&str> = path.split('.').collect();
        let (last, ancestors) = segs.split_last().expect("split yields one segment");
        let mut level = &mut self.roots;
        for seg in ancestors {
            level = &mut stub_at(level, seg).members;
        }
        let slot = stub_at(level, last);
        let kept = std::mem::take(&mut slot.members);
        *slot = item;
        for child in kept {
            if !slot.members.iter().any(|m| m.name == child.name) {
                slot.members.push(child);
            }
        }
    }

    /// The typed objects of the top-level entries, keyed by their names.
    pub(super) fn into_objects(self) -> Result<BTreeMap<String, Object>> {
        let named: BTreeMap<&str, &Entry<PySig>> =
            self.roots.iter().map(|e| (e.name.as_str(), e)).collect();
        named
            .into_iter()
            .map(|(n, e)| Ok((n.to_string(), Object::from_entry(e)?)))
            .collect()
    }
}

/// The entry named `name` at this level, creating a module stub when the level has none.
fn stub_at<'a>(level: &'a mut Vec<Entry<PySig>>, name: &str) -> &'a mut Entry<PySig> {
    let index = match level.iter().rposition(|e| e.name == name) {
        Some(i) => i,
        None => {
            level.push(Entry::new(
                "module",
                name.to_string(),
                vec![],
                PySig::default(),
            ));
            level.len() - 1
        }
    };
    &mut level[index]
}
