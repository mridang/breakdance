//! Reads one class or module page into the entry the converter merges.

use super::constants::read_constants;
use super::docs::{doc_text, notes};
use super::helpers::{kids, sel};
use super::methods::read_methods;
use super::page::{field, names, summary};
use super::tags::tag_sections;
use crate::base::html::{Entry, Page, Source, has_class};
use crate::ruby::dump::RbSig;
use anyhow::{Result, bail};

/// Reads the page of the class or module `name` (`kind` says which) into its entry.
pub(crate) fn read_page(doc: &Page, kind: &'static str, name: &str) -> Result<Entry<RbSig>> {
    let Some(content) = doc.select("#content")?.into_iter().next() else {
        bail!("{name}: no content element");
    };
    let vis_of = summary(content);
    let mut members = read_constants(content, name);
    members.extend(read_methods(content, name, &vis_of));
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
    let sig = RbSig {
        file: field(content, "Defined in:").and_then(|dd| {
            dd.text()
                .flat_map(str::lines)
                .map(str::trim)
                .find(|l| !l.is_empty())
                .map(String::from)
        }),
        tags,
        extends: field(content, "Extends:").map(names).unwrap_or_default(),
        inherits: superclass.is_some(),
        ..Default::default()
    };
    let mut entry = Entry::new(kind, name.into(), vec![], sig);
    entry.docs = overview.and_then(doc_text);
    entry.bases = superclass
        .into_iter()
        .chain(field(content, "Includes:").map(names).unwrap_or_default())
        .collect();
    entry.members = members;
    Ok(entry)
}
