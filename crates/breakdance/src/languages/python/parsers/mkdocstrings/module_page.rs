//! The mkdocstrings-python module pages: each page's module entry and the places its source blocks
//! name, read through the dialect. The module tree the entries form is built by the language.

use super::dialect::PyDialect;
use crate::base::html::Entry;
use crate::languages::python::listing::Listing;
use crate::languages::python::model::{Item, NOT_TOTAL, Object, Place, PySig};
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
        let listings: BTreeMap<String, Listing> = self
            .0
            .iter()
            .flat_map(|text| PyDialect::read_listings(text))
            .collect();
        let mut lines = BTreeMap::new();
        for (name, object) in &objects {
            Self::declared(name, object, &listings, &mut lines);
        }
        for (name, object) in &mut objects {
            object.number(name, &lines);
        }
        for (path, listing) in &listings {
            let not_total = listing
                .class_header()
                .is_some_and(|header| header.contains("total=False"));
            if let Some(class) = not_total.then(|| Self::find(&mut objects, path)).flatten() {
                class.labels.push(NOT_TOTAL.to_string());
            }
        }
        let defined = Self::defined(&objects);
        objects
            .values_mut()
            .for_each(|object| Self::without_imports(object, &defined));
        Ok(objects)
    }

    /// The object at the dotted `path`, below one of the top-level `objects`.
    fn find<'a>(objects: &'a mut BTreeMap<String, Object>, path: &str) -> Option<&'a mut Object> {
        match path.split_once('.') {
            None => objects.get_mut(path),
            Some((first, rest)) => Self::find(&mut objects.get_mut(first)?.members, rest),
        }
    }

    /// Adds the line of each class attribute and property below `object` that its class's
    /// numbered source declares. Neither has a source block of its own.
    fn declared(
        path: &str,
        object: &Object,
        listings: &BTreeMap<String, Listing>,
        lines: &mut BTreeMap<String, u32>,
    ) {
        for (name, member) in &object.members {
            let at = format!("{path}.{name}");
            if let Some(body) = listings.get(path) {
                let indent = body.indent() + 4;
                let line = match &member.item {
                    Item::Attribute { .. } => body.variable(name, indent),
                    Item::Function { .. } if member.has_label("property") => {
                        body.function(name, indent)
                    }
                    _ => None,
                };
                lines.extend(line.map(|line| (at.clone(), line)));
            }
            Self::declared(&at, member, listings, lines);
        }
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

    /// The module with each member that its source block places in another file, which defines a
    /// member of the same name, as `from pkg.models import *` makes a page show a class that
    /// `pkg.models` also shows. The file that defines it reports its members, so the member is
    /// removed. A package's `__init__.py` re-exports on purpose, and dropping a name from it breaks
    /// `from pkg import name`, so a package keeps the member as a bare name: its kind, with no
    /// members, signature or docstring, which the defining file reports.
    fn without_imports(module: &mut Object, defined: &BTreeMap<String, Vec<String>>) {
        let own = module.place.as_ref().map(|place| place.location().file);
        let package = own
            .as_deref()
            .is_some_and(|file| file.ends_with("__init__.py"));
        let place = module.place.clone();
        let members = std::mem::take(&mut module.members);
        module.members = members
            .into_iter()
            .filter_map(|(name, member)| {
                let file = member.place.as_ref().map(|place| place.location().file);
                let elsewhere = file.is_some() && file != own;
                let known = file.and_then(|file| defined.get(&file));
                let imported = elsewhere
                    && known.is_some_and(|names| names.contains(&member.name))
                    && !matches!(member.item, Item::Module);
                match (imported, package) {
                    (false, _) => Some((name, member)),
                    (true, true) => Some((name, member.reexported(place.clone()))),
                    (true, false) => None,
                }
            })
            .collect();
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
