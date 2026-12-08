//! The mkdocstrings-python module pages: each page's module entry and the places its source blocks
//! name, read through the dialect. The module tree the entries form is built by the language.

use super::dialect::PyDialect;
use crate::base::html::Entry;
use crate::languages::python::model::{Object, Place, PySig};
use crate::languages::python::module_tree;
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
        let modules: Vec<Entry<PySig>> = entries
            .into_iter()
            .flatten()
            .filter(|e| e.kind == "module")
            .collect();
        ensure!(
            !modules.is_empty(),
            "no mkdocstrings-python module pages among the inputs (div.doc-object.doc-module)"
        );
        module_tree::objects(modules, &places)
    }
}
