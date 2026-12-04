//! One declaration being converted: its symbol with the fields every declaration shares, and the
//! docblock parsed beside it.

use crate::languages::php::convert::doc::Doc;
use crate::model::*;

/// A declaration's symbol with the id, kind, name, parent, docs, deprecation and internal flag set
/// from its raw docblock, and the parsed docblock kept for the fields the caller still reads.
pub(crate) struct Declaration {
    pub(crate) symbol: Symbol,
    pub(crate) doc: Option<Doc>,
}

impl Declaration {
    /// Builds the declaration. `flag` is the deprecated flag the page gives.
    pub(crate) fn new(
        id: String,
        kind: Kind,
        name: &str,
        parent: Option<&str>,
        raw_doc: Option<&str>,
        flag: bool,
    ) -> Self {
        let mut symbol = Symbol::new(id, kind, name);
        symbol.parent = parent.map(String::from);
        let doc = raw_doc.map(Doc::parse);
        symbol.deprecated = Deprecation::read(doc.as_ref(), flag);
        symbol.internal = doc.as_ref().is_some_and(|d| d.has_tag("internal"));
        symbol.docs = doc
            .as_ref()
            .map(|d| d.description.clone())
            .filter(|d| !d.is_empty());
        Self { symbol, doc }
    }
}
