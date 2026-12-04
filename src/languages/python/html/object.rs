//! The typed object one placed entry becomes: its name, labels, docstring, the fields its kind
//! carries, and its members keyed by name.

use super::item::Item;
use super::py_sig::PySig;
use crate::base::html::Entry;
use anyhow::Result;
use std::collections::BTreeMap;

/// One object read from a page.
pub(in crate::languages::python) struct Object {
    pub(in crate::languages::python) name: String,
    pub(in crate::languages::python) labels: Vec<String>,
    pub(in crate::languages::python) docs: Option<String>,
    pub(in crate::languages::python) item: Item,
    /// Members keyed by name. A name read twice keeps the later entry.
    pub(in crate::languages::python) members: BTreeMap<String, Object>,
}

impl Object {
    /// The typed object for one placed entry, with its members converted the same way.
    pub(super) fn from_entry(e: &Entry<PySig>) -> Result<Self> {
        let item = Item::from_entry(e)?;
        let named: BTreeMap<&str, &Entry<PySig>> =
            e.members.iter().map(|c| (c.name.as_str(), c)).collect();
        let members = named
            .into_iter()
            .map(|(n, c)| Ok((n.to_string(), Object::from_entry(c)?)))
            .collect::<Result<_>>()?;
        Ok(Object {
            name: e.name.clone(),
            labels: e.labels.clone(),
            docs: e.docs.clone(),
            item,
            members,
        })
    }

    /// Whether the object carries `label` (`property`, `classmethod`, ...).
    pub(in crate::languages::python) fn has_label(&self, label: &str) -> bool {
        self.labels.iter().any(|l| l == label)
    }
}
