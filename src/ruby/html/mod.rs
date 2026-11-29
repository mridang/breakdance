//! Reads YARD's HTML pages (`yard doc`, default template) into the same input the JSON dump gives.

mod constants;
mod docs;
mod entry;
mod heading;
mod helpers;
mod member;
mod methods;
mod page;
mod read_page;
mod tags;

use crate::ruby::dump::Input;
use anyhow::{Result, anyhow, bail};
use helpers::{sel, text};
use page::page;
use read_page::read_page;
use scraper::Html;
use serde_json::json;

/// Reads the class and module pages among the inputs into one input, with the YARD version that wrote them.
pub(crate) fn read(pages: &[&str]) -> Result<(Input, Option<String>)> {
    if pages.is_empty() {
        bail!("no YARD HTML pages given");
    }
    let mut objs = vec![];
    let mut version = None;
    for p in pages {
        let doc = Html::parse_document(p);
        if version.is_none() {
            version = doc
                .select(&sel("title"))
                .next()
                .map(text)
                .and_then(|t| t.split("YARD ").nth(1).map(str::to_string))
                .and_then(|v| v.split_whitespace().next().map(str::to_string));
        }
        if let Some((kind, name)) = page(&doc) {
            objs.push(read_page(&doc, kind, &name)?);
        }
    }
    if objs.is_empty() {
        return Err(anyhow!(
            "no YARD class or module pages among the inputs (pass the directory yard doc wrote)"
        ));
    }
    let input = Input {
        format_version: Some(json!(1)),
        yard_version: version.clone(),
        rbs_version: None,
        yard: objs,
        rbs: vec![],
        html: true,
    };
    Ok((input, version))
}
