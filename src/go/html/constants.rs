//! Reads constant and variable blocks from a pkg.go.dev page.

use super::links::{Links, flatten};
use super::values::parse_values;
use crate::base::html::{Page, collapse_whitespace};
use crate::go::dump::ValueSpec;
use scraper::ElementRef;

/// Reads every constant and variable block on the page into value specs, with their documentation.
pub fn constant_values(page: &Page, path: &str, vis: &str) -> anyhow::Result<Vec<ValueSpec>> {
    let mut values = vec![];
    for section in
        page.select("section.Documentation-constants, section.Documentation-variables")?
    {
        for pre in section
            .descendants()
            .filter_map(ElementRef::wrap)
            .filter(|e| e.value().name() == "pre")
        {
            let mut links = Links::new();
            let text = flatten(pre, path, &mut links);
            let docs = pre
                .next_siblings()
                .filter_map(ElementRef::wrap)
                .take_while(|s| s.value().name() != "pre")
                .filter(|s| s.value().name() == "p")
                .map(|p| collapse_whitespace(&flatten(p, path, &mut links)))
                .collect::<Vec<_>>()
                .join("\n\n");
            values.extend(parse_values(&text, &docs, vis, path, &links));
        }
    }
    Ok(values)
}
