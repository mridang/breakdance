//! Reads one class or module page into the YARD object the converter merges.

use super::constants::read_constants;
use super::docs::{doc_text, notes};
use super::helpers::{kids, sel};
use super::methods::read_methods;
use super::page::{field, names, summary};
use super::tags::tag_sections;
use crate::base::html::{Page, Source, has_class};
use crate::ruby::dump::YObj;
use anyhow::{Result, bail};

/// Reads the page of the class or module `name` (`kind` says which) into a YARD object.
pub(crate) fn read_page(doc: &Page, kind: &str, name: &str) -> Result<YObj> {
    let Some(content) = doc.select("#content")?.into_iter().next() else {
        bail!("{name}: no content element");
    };
    let vis_of = summary(content);
    let (methods, attributes) = read_methods(content, name, &vis_of);
    let constants = read_constants(content);
    let overview = kids(content)
        .into_iter()
        .find(|c| has_class(c, "docstring"));
    let mut tags = kids(content)
        .into_iter()
        .find(|c| has_class(c, "tags"))
        .map(tag_sections)
        .unwrap_or_default();
    if let Some(ds) = overview {
        tags.extend(notes(ds));
    }
    let superclass = match (kind, field(content, "Inherits:")) {
        ("class", Some(dd)) => dd
            .select(&sel(".inheritName"))
            .next()
            .map(|e| Source::Text.read(e)),
        _ => None,
    };
    Ok(YObj {
        kind: Some(kind.into()),
        path: Some(name.into()),
        file: field(content, "Defined in:").and_then(|dd| {
            dd.text()
                .flat_map(str::lines)
                .map(str::trim)
                .find(|l| !l.is_empty())
                .map(String::from)
        }),
        line: None,
        superclass,
        includes: field(content, "Includes:").map(names).unwrap_or_default(),
        extends: field(content, "Extends:").map(names).unwrap_or_default(),
        prepends: vec![],
        docstring: overview.and_then(doc_text),
        tags,
        constants,
        methods,
        attributes,
    })
}
