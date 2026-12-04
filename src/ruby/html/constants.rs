//! Reads a page's constants: each `dt` with its id and the value in the following `dd`.

use super::docs::doc_text;
use super::helpers::{kids, sel};
use crate::base::html::{Entry, Source};
use crate::ruby::dump::{Access, RbSig};
use scraper::ElementRef;

/// The constants a page lists under the type `owner`, with their values and docstrings.
pub(crate) fn read_constants(content: ElementRef, owner: &str) -> Vec<Entry<RbSig>> {
    let mut constants = vec![];
    for dl in content.select(&sel("dl.constants")) {
        let mut pending: Option<Entry<RbSig>> = None;
        for c in kids(dl) {
            match c.value().name() {
                "dt" => {
                    pending = c
                        .value()
                        .attr("id")
                        .and_then(|id| id.strip_suffix("-constant"))
                        .map(|n| {
                            let sig = RbSig {
                                visibility: Some(Access::Public),
                                ..Default::default()
                            };
                            let mut e =
                                Entry::new("constant", format!("{owner}::{n}"), vec![], sig);
                            e.name = n.to_string();
                            e.docs = c.select(&sel(".docstring")).next().and_then(doc_text);
                            e
                        });
                }
                "dd" => {
                    if let Some(mut k) = pending.take() {
                        k.sig.value = c.select(&sel("pre")).next().map(|e| Source::Text.read(e));
                        constants.push(k);
                    }
                }
                _ => {}
            }
        }
    }
    constants
}
