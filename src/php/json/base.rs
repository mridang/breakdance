//! The common fields of every symbol built from its raw input: docs, deprecation, internal flag and
//! annotations.

use crate::model::*;
use crate::php::json::attrs::*;
use crate::php::json::deprecation::*;
use crate::php::json::doc::*;
use crate::php::json::members::*;

/// The parsed docblock of one declaration, kept next to the symbol it documents.
pub(crate) struct DocInfo {
    pub(crate) doc: Option<Doc>,
}

/// Builds the symbol of one declaration with its id, kind, name, parent, docs, deprecation,
/// internal flag and annotations, and returns the parsed docblock beside it.
pub(crate) fn base_symbol(
    id: String,
    kind: Kind,
    name: &str,
    parent: Option<&str>,
    raw_doc: &Option<String>,
    flag: bool,
    attrs: &[Attr],
) -> (Symbol, DocInfo) {
    let mut s = Symbol::new(id, kind, name);
    s.parent = parent.map(String::from);
    let doc = raw_doc.as_deref().map(parse_doc);
    s.deprecated = deprecation(doc.as_ref(), flag, attrs);
    s.internal = doc
        .as_ref()
        .is_some_and(|d| d.tags.iter().any(|t| t.name == "internal"));
    s.docs = doc
        .as_ref()
        .map(|d| d.description.clone())
        .filter(|d| !d.is_empty());
    s.annotations = annotations(attrs);
    (s, DocInfo { doc })
}
