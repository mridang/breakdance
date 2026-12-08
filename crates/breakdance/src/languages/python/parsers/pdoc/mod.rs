//! The pdoc reader. pdoc 15 writes one HTML page per module, each naming pdoc as its generator. The
//! page reader turns each module page into the module entry the shared model is built from; the
//! module tree and the conversion are the language's, so a symbol is the same whichever generator
//! wrote the pages.

mod page;

use crate::languages::python::convert::Converter;
use crate::languages::python::model::Place;
use crate::languages::python::module_tree;
use crate::model::Snapshot;
use anyhow::{Result, ensure};
use std::collections::BTreeMap;

/// What pdoc's HTML does not carry, recorded on every symbol read from it. pdoc names no file for
/// an object, so every symbol is placed by its module's dotted path.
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
    let objects = module_tree::objects(modules, &BTreeMap::<String, Place>::new())?;
    Ok(Converter::new(&objects).snapshot("pdoc (html)", HTML_MISSING))
}
