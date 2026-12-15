//! The mkdocstrings-python module pages: each page's module entry and the places its source blocks
//! name, read through the dialect. The module tree the entries form is built by the language.

use super::dialect::PyDialect;
use crate::base::html::Entry;
use crate::languages::python::model::{Item, Object, Place, PySig};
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
        let mut objects = module_tree::objects(modules, &places)?;
        let defined = Self::defined(&objects);
        objects
            .values_mut()
            .for_each(|object| Self::without_imports(object, &defined));
        Ok(objects)
    }

    /// The names each file defines: the members of each module, by the file the module is placed
    /// in.
    fn defined(objects: &BTreeMap<String, Object>) -> BTreeMap<String, Vec<String>> {
        let mut defined: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut modules: Vec<&Object> = objects.values().collect();
        while let Some(module) = modules.pop() {
            if let (Item::Module, Some(place)) = (&module.item, &module.place) {
                let names = module.members.values().map(|m| m.name.clone());
                defined
                    .entry(place.location().file)
                    .or_default()
                    .extend(names);
            }
            modules.extend(
                module
                    .members
                    .values()
                    .filter(|m| matches!(m.item, Item::Module)),
            );
        }
        defined
    }

    /// The module with each member removed whose source block names another file that defines a
    /// member of the same name, as `from pkg.models import *` makes a page show a class that
    /// `pkg.models` also shows. The file that defines it reports it.
    fn without_imports(module: &mut Object, defined: &BTreeMap<String, Vec<String>>) {
        let own = module.place.as_ref().map(|place| place.location().file);
        module.members.retain(|_, member| {
            let file = member.place.as_ref().map(|place| place.location().file);
            let elsewhere = file.is_some() && file != own;
            let known = file.and_then(|file| defined.get(&file));
            let same = member.name.as_str();
            let imported = elsewhere && known.is_some_and(|names| names.iter().any(|n| n == same));
            !imported || matches!(member.item, Item::Module)
        });
        module
            .members
            .values_mut()
            .filter(|member| matches!(member.item, Item::Module))
            .for_each(|member| Self::without_imports(member, defined));
    }
}

#[cfg(test)]
#[path = "module_page.test.rs"]
mod tests;
