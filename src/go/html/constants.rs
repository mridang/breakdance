//! Reads constant and variable blocks from a pkg.go.dev page.

use super::dialect::GoSig;
use super::links::{Links, flatten};
use crate::base::html::{Entry, Page, collapse_whitespace};
use scraper::ElementRef;

/// Reads every constant and variable block on the page into `value` entries holding the block as
/// the declaration, with their documentation.
pub fn constant_values(page: &Page, path: &str) -> anyhow::Result<Vec<Entry<GoSig>>> {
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
            let sig = GoSig {
                data_kind: String::new(),
                decl: Some(text),
                extra: vec![],
                links,
            };
            let mut entry = Entry::new("value", String::new(), vec![], sig);
            entry.docs = Some(docs);
            values.push(entry);
        }
    }
    Ok(values)
}
