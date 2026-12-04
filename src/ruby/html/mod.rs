//! Reads YARD's HTML pages (`yard doc`, default template) into the same input the JSON dump gives.

mod constants;
mod dialect;
mod docs;
mod entry;
mod heading;
mod helpers;
mod member;
mod methods;
mod page;
mod read_page;
mod tags;

use crate::base::html::{Page, Reader};
use crate::ruby::dump::Input;
use anyhow::{Result, anyhow, bail};
use dialect::RubyDialect;
use serde_json::json;

/// Reads the class and module pages among the inputs into one input, with the YARD version that
/// wrote them.
pub(crate) fn read(pages: &[&str]) -> Result<(Input, Option<String>)> {
    if pages.is_empty() {
        bail!("no YARD HTML pages given");
    }
    let mut objs = vec![];
    let mut version = None;
    let reader = Reader {
        dialect: RubyDialect,
    };
    for p in pages {
        let doc = Page::parse(p);
        if version.is_none() {
            version = doc
                .first_text("title")?
                .and_then(|t| t.split("YARD ").nth(1).map(str::to_string))
                .and_then(|v| v.split_whitespace().next().map(str::to_string));
        }
        objs.extend(reader.objects(&doc)?.into_iter().map(|e| e.sig));
    }
    if objs.is_empty() {
        return Err(anyhow!(
            "no YARD class or module pages among the inputs (pass the directory yard doc wrote)"
        ));
    }
    let input = Input {
        format_version: Some(json!(1)),
        yard_version: version.clone(),
        yard: objs,
        rbs: vec![],
        html: true,
    };
    Ok((input, version))
}
