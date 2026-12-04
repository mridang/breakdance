//! The common fields of every symbol built from its input: docs, deprecation and the internal flag.

use crate::model::*;
use crate::php::convert::deprecation::*;
use crate::php::convert::doc::*;

/// The parsed docblock of one declaration, kept next to the symbol it documents.
pub(crate) struct DocInfo {
    pub(crate) doc: Option<Doc>,
}

/// Builds the symbol of one declaration with its id, kind, name, parent, docs and deprecation,
/// and returns the parsed docblock beside it. `flag` is the deprecated flag the page gives.
pub(crate) fn base_symbol(
    id: String,
    kind: Kind,
    name: &str,
    parent: Option<&str>,
    raw_doc: &Option<String>,
    flag: bool,
) -> (Symbol, DocInfo) {
    let mut s = Symbol::new(id, kind, name);
    s.parent = parent.map(String::from);
    let doc = raw_doc.as_deref().map(parse_doc);
    s.deprecated = deprecation(doc.as_ref(), flag);
    s.internal = doc
        .as_ref()
        .is_some_and(|d| d.tags.iter().any(|t| t.name == "internal"));
    s.docs = doc
        .as_ref()
        .map(|d| d.description.clone())
        .filter(|d| !d.is_empty());
    (s, DocInfo { doc })
}
