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
use std::collections::BTreeMap;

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
    let modules: Vec<_> = pages.iter().filter_map(|text| page::read(text)).collect();
    ensure!(
        !modules.is_empty(),
        "no pdoc module pages among the inputs (meta name=\"generator\" content=\"pdoc\")"
    );
    let places = packaged(&modules);
    let mut objects = module_tree::objects(modules, &places)?;
    let lines: BTreeMap<String, u32> = pages.iter().flat_map(|text| page::lines(text)).collect();
    for (name, object) in &mut objects {
        object.number(name, &lines);
    }
    Ok(Converter::new(&objects).snapshot("pdoc (html)", HTML_MISSING))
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
