//! Reads a page's constants: each `dt` with its id and the value in the following `dd`.

use super::docs::doc_text;
use super::helpers::{kids, sel};
use crate::base::html::Source;
use crate::ruby::dump::YConst;
use scraper::ElementRef;

/// The constants a page lists, with their values and docstrings.
pub(crate) fn read_constants(content: ElementRef) -> Vec<YConst> {
    let mut constants = vec![];
    for dl in content.select(&sel("dl.constants")) {
        let mut pending: Option<YConst> = None;
        for c in kids(dl) {
            match c.value().name() {
                "dt" => {
                    pending = c
                        .value()
                        .attr("id")
                        .and_then(|id| id.strip_suffix("-constant"))
                        .map(|n| YConst {
                            name: n.to_string(),
                            value: None,
                            visibility: Some("public".into()),
                            docstring: c.select(&sel(".docstring")).next().and_then(doc_text),
                        });
                }
                "dd" => {
                    if let Some(mut k) = pending.take() {
                        k.value = c.select(&sel("pre")).next().map(|e| Source::Text.read(e));
                        constants.push(k);
                    }
                }
                _ => {}
            }
        }
    }
    constants
}
