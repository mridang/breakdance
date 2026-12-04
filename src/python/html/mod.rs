//! Reads rendered mkdocstrings-python pages into typed objects the conversion reads.
//!
//! Each module object becomes a module, classes and functions nest under their module, and a
//! signature is split into parameters (their annotations and defaults stay text).

mod dialect;
mod object;
mod params;
mod place;
mod signature;

use crate::base::html::{Entry, Page, Reader};
use anyhow::{Result, bail};
use dialect::{PyDialect, PySig};
use object::to_object;
use place::place;
use std::collections::BTreeMap;

pub(in crate::python) use object::{Item, Object};
pub(in crate::python) use params::{ArgKind, Parameter};
use signature::*;

/// The module objects of the pages, keyed by their top-level name.
pub(in crate::python) fn read(pages: &[&str]) -> Result<BTreeMap<String, Object>> {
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
    named
        .into_iter()
        .map(|(n, e)| Ok((n.to_string(), to_object(e)?)))
        .collect()
}
