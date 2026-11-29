//! Reads the javadoc HTML pages into class records, and the constants page they may include.

use super::class::class_page;
use super::constants::constants;
use super::text::sel;
use crate::java::dump::JType;
use anyhow::{Result, bail};
use scraper::Html;
use std::collections::BTreeMap;

/// Reads the pages. Returns the class records and whether `constant-values.html` was given.
pub(crate) fn read(pages: &[&str]) -> Result<(Vec<JType>, bool)> {
    let parsed: Vec<Html> = pages.iter().map(|p| Html::parse_document(p)).collect();
    let mut consts = BTreeMap::new();
    let mut has_constants = false;
    for doc in &parsed {
        if doc
            .select(&sel("section.constants-summary"))
            .next()
            .is_some()
        {
            has_constants = true;
            constants(doc, &mut consts);
        }
    }
    let types: Vec<JType> = parsed
        .iter()
        .filter_map(|doc| class_page(doc, &consts))
        .collect();
    if types.is_empty() {
        bail!("no javadoc class pages in the java HTML input");
    }
    Ok((types, has_constants))
}
