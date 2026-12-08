//! The mkdocstrings-python reader. Each module page is read through the declarative layout in
//! `dialect` and placed into the module tree by `module_page`; the shared conversion then builds
//! the snapshot.

mod dialect;
mod module_page;

use crate::languages::python::convert::Converter;
use crate::model::Snapshot;
use anyhow::Result;
use module_page::ModulePages;

/// What the rendered pages do not carry, recorded on every symbol read from HTML.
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

/// Convert the mkdocstrings-python HTML pages (one per module) into a [`Snapshot`]. Pages that
/// hold no module object (the site index, 404, search) are skipped.
pub(in crate::languages::python) fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    let modules = ModulePages(pages).read()?;
    Ok(Converter::new(&modules).snapshot("mkdocstrings-python (html)", HTML_MISSING))
}
