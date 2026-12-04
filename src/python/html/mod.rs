//! Reads rendered mkdocstrings-python pages into the Griffe dump shape the JSON conversion reads.
//!
//! Each module object becomes a `module` node, classes and functions nest under their module, and a
//! signature is split into parameter records (their annotations and defaults stay text).

mod dialect;
mod item;
mod params;
mod place;
mod signature;

use crate::base::html::{Entry, Page, Reader};
use anyhow::{Result, bail};
use dialect::{PyDialect, PySig};
use item::to_value;
use place::place;
use serde_json::Value;
use std::collections::BTreeMap;

use signature::*;

pub(super) fn dump(pages: &[&str]) -> Result<Value> {
    if pages.is_empty() {
        bail!("no python HTML pages given");
    }
    let reader = Reader { dialect: PyDialect };
    let mut roots: Vec<Entry<PySig>> = vec![];
    for text in pages {
        for entry in reader.objects(&Page::parse(text))? {
            if entry.kind == "module" {
                place(&mut roots, entry);
            }
        }
    }
    if roots.is_empty() {
        bail!("no mkdocstrings-python module pages among the inputs (div.doc-object.doc-module)");
    }
    let named: BTreeMap<&str, &Entry<PySig>> = roots.iter().map(|e| (e.name.as_str(), e)).collect();
    Ok(Value::Object(
        named
            .into_iter()
            .map(|(n, e)| (n.to_string(), to_value(e)))
            .collect(),
    ))
}
