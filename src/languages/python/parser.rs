//! Entry points that read mkdocstrings-python HTML pages into a snapshot.

use super::convert::Converter;
use super::module_page::ModulePages;
use crate::model::Snapshot;
use anyhow::Result;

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
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    let modules = ModulePages(pages).read()?;
    Ok(Converter::new(&modules).snapshot("mkdocstrings-python (html)", HTML_MISSING))
}
