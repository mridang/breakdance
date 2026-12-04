//! Entry points that read mkdocstrings-python HTML pages into a snapshot.

use super::html;
use super::json::adapt_value;
use crate::model::Snapshot;
use anyhow::Result;
use serde_json::Value;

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
    let dump = html::dump(pages)?;
    let mut snap = adapt_value(&dump, "mkdocstrings-python (html)")?;
    for s in &mut snap.symbols {
        s.ext
            .insert("htmlMissing".into(), Value::from(HTML_MISSING.to_vec()));
    }
    Ok(snap)
}
