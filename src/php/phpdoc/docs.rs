//! Docblock reading for the phpDocumentor reader: the parsed docblock of a node and the symbol
//! fields it sets.

use crate::model::*;
use crate::php::convert::doc::*;
use crate::php::convert::doc_tag::*;
use crate::php::phpdoc::tree::*;

/// Rebuild one docblock tag as the `@name type $var description` body that `crate::php::convert`
/// parses.
pub(crate) fn doc_tag(t: &Node) -> DocTag {
    let mut parts = vec![];
    for piece in [t.attr("type"), t.attr("variable"), t.attr("description")] {
        if !piece.is_empty() {
            parts.push(piece.to_string());
        }
    }
    DocTag {
        name: t.attr("name").to_string(),
        body: parts.join(" "),
    }
}

/// The parsed docblock of a node, or `None` when the node has no docblock element.
pub(crate) fn docblock(owner: &Node) -> Option<Doc> {
    let d = owner.child("docblock")?;
    let mut description = d.child_text("description");
    let long = d.child_text("long-description");
    if !long.is_empty() {
        description = format!("{description}\n\n{long}").trim().to_string();
    }
    Some(Doc {
        description,
        tags: d.all("tag").map(doc_tag).collect(),
    })
}

/// Sets the description, deprecation and internal flags of a symbol from its parsed docblock.
pub(crate) fn set_docs(s: &mut Symbol, doc: Option<&Doc>) {
    s.deprecated = Deprecation::read(doc, false);
    s.internal = doc.is_some_and(|d| d.tags.iter().any(|t| t.name == "internal"));
    s.docs = doc.map(|d| d.description.clone()).filter(|d| !d.is_empty());
}
