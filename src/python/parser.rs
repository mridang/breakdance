//! Entry points that read Python input, either Griffe JSON or mkdocstrings HTML, into a snapshot.

use super::html;
use super::json::adapt_value;
use crate::model::Snapshot;
use anyhow::{Result, anyhow};
use serde_json::Value;

/// Convert the raw python tool output into a [`Snapshot`].
pub fn adapt(input: &str) -> Result<Snapshot> {
    let root: Value =
        serde_json::from_str(input).map_err(|e| anyhow!("invalid griffe JSON: {e}"))?;
    adapt_value(&root, "griffe")
}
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
