//! The pdoc reader. pdoc 15 writes one HTML page per module, each naming pdoc as its generator. The
//! page reader turns each module page into the module entry the shared model is built from; the
//! module tree and the conversion are the language's, so a symbol is the same whichever generator
//! wrote the pages.

mod page;

use crate::base::html::Entry;
use crate::languages::python::convert::Converter;
use crate::languages::python::model::Place;
use crate::languages::python::model::PySig;
use crate::languages::python::module_tree;
use crate::model::Snapshot;
use anyhow::{Result, ensure};
use std::collections::{BTreeMap, BTreeSet};

/// What pdoc's HTML does not carry, recorded on every symbol read from it. pdoc names no file for
/// an object, so every symbol is placed by its module's dotted path, on the line the module's
/// embedded source declares it on.
const HTML_MISSING: &[&str] = &[
    "decorators",
    "exports",
    "metaclass",
    "source",
    "raw_docstring",
    "type_arguments",
    "import_origin",
    "reexports",
];

/// Convert the pdoc HTML pages (one per module) into a [`Snapshot`]. Pages that are not pdoc
/// module pages (the redirect at the root, the search index) are skipped.
pub(in crate::languages::python) fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    let mut modules: Vec<_> = pages.iter().filter_map(|text| page::read(text)).collect();
    ensure!(
        !modules.is_empty(),
        "no pdoc module pages among the inputs (meta name=\"generator\" content=\"pdoc\")"
    );
    let lines: BTreeMap<String, u32> = pages.iter().flat_map(|text| page::lines(text)).collect();
    let declared = declared_classes(&modules, &lines);
    modules
        .iter_mut()
        .for_each(|module| unlist_reexported(module, &lines, &declared));
    let places = packaged(&modules);
    let mut objects = module_tree::objects(modules, &places)?;
    for (name, object) in &mut objects {
        object.number(name, &lines);
    }
    Ok(Converter::new(&objects).snapshot("pdoc (html)", HTML_MISSING))
}

/// The dotted paths of the classes a page declares: those whose source block sits in the source its
/// own page embeds, so the page carries their line.
fn declared_classes(modules: &[Entry<PySig>], lines: &BTreeMap<String, u32>) -> BTreeSet<String> {
    let mut declared = BTreeSet::new();
    let mut stack: Vec<&Entry<PySig>> = modules.iter().collect();
    while let Some(entry) = stack.pop() {
        if entry.kind == "class" && lines.contains_key(&entry.path) {
            declared.insert(entry.path.clone());
        }
        stack.extend(entry.members.iter());
    }
    declared
}

/// Drops the members of a class a module only re-exports. pdoc lists a re-exported class again on
/// the page of the module that exports it, members and all, but the module's embedded source does
/// not hold the class, and the module that declares it lists it with its source. The members are
/// read where the class is declared, so each is reported once, at its file. A class kept without
/// members still shows when the re-export itself is removed.
fn unlist_reexported(
    module: &mut Entry<PySig>,
    lines: &BTreeMap<String, u32>,
    declared: &BTreeSet<String>,
) {
    let has_source = lines
        .keys()
        .any(|path| path.starts_with(&format!("{}.", module.path)));
    let here = module.path.clone();
    for member in &mut module.members {
        if member.kind == "module" {
            unlist_reexported(member, lines, declared);
        } else if has_source
            && member.kind == "class"
            && !lines.contains_key(&member.path)
            && declared
                .iter()
                .any(|path| path != &member.path && path.rsplit('.').next() == Some(&member.name))
            && member.path.starts_with(&here)
        {
            member.members.clear();
        }
    }
}

/// The `__init__.py` of each package module, for every object its page lists. pdoc lists only
/// what the module defines or exports, so these objects live in the package's own file, which
/// the module's dotted path gives.
fn packaged(modules: &[Entry<PySig>]) -> BTreeMap<String, Place> {
    let mut places = BTreeMap::new();
    for module in modules {
        let package = module.members.iter().any(|m| m.kind == "module");
        if package || !module.path.contains('.') {
            let place = Place::module(&module.path, true);
            module
                .members
                .iter()
                .for_each(|m| owned(m, &place, &mut places));
        }
        places.extend(packaged(&module.members));
    }
    places
}

/// `place` for the entry and for each of its members, down to the members of a nested module.
fn owned(entry: &Entry<PySig>, place: &Place, places: &mut BTreeMap<String, Place>) {
    if entry.kind == "module" {
        return;
    }
    places.insert(entry.path.clone(), place.clone());
    entry.members.iter().for_each(|m| owned(m, place, places));
}

#[cfg(test)]
#[path = "mod.test.rs"]
mod tests;
