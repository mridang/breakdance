//! Reads rendered mkdocstrings-python pages into the Griffe dump shape the JSON conversion reads.
//!
//! Each module object becomes a `module` node, classes and functions nest under their module, and a
//! signature is split into parameter records (their annotations and defaults stay text).

mod docs;
mod item;
mod nodes;
mod params;
mod place;
mod read;
mod signature;

use crate::base::html::{Source, has_class};
use anyhow::{Result, bail};
use scraper::{ElementRef, Html, Selector};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

use docs::*;
use item::*;
use nodes::*;
use params::*;
use place::*;
use read::*;
use signature::*;

pub(super) fn dump(pages: &[&str]) -> Result<Value> {
    if pages.is_empty() {
        bail!("no python HTML pages given");
    }
    let mut roots: BTreeMap<String, Item> = BTreeMap::new();
    for page in pages {
        let doc = Html::parse_document(page);
        let mut objects = vec![];
        child_objects(doc.root_element(), &mut objects);
        for el in objects {
            if kind_of_object(&el) != Some("module") {
                continue;
            }
            if let Some((path, item)) = read_object(el, false) {
                place(&mut roots, &path, item);
            }
        }
    }
    if roots.is_empty() {
        bail!("no mkdocstrings-python module pages among the inputs (div.doc-object.doc-module)");
    }
    Ok(Value::Object(
        roots
            .iter()
            .map(|(n, m)| (n.clone(), m.to_value(n)))
            .collect(),
    ))
}
