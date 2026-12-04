//! Reads rendered mkdocstrings-python pages into typed objects the conversion reads.
//!
//! Each module object becomes a module, classes and functions nest under their module, and a
//! signature is split into parameters (their annotations and defaults stay text). The page
//! layout is declared by `PyDialect`; the entries it yields are placed in a `Tree` and read into
//! `Object`s.

mod arg_kind;
mod dialect;
mod item;
mod object;
mod parameter;
mod py_sig;
mod signature;
mod tree;

use crate::base::html::{Page, Reader};
use anyhow::{Result, bail};
use dialect::PyDialect;
use std::collections::BTreeMap;
use tree::Tree;

pub(in crate::languages::python) use arg_kind::ArgKind;
pub(in crate::languages::python) use item::Item;
pub(in crate::languages::python) use object::Object;
pub(in crate::languages::python) use parameter::Parameter;

/// The module objects of the pages, keyed by their top-level name.
pub(in crate::languages::python) fn read(pages: &[&str]) -> Result<BTreeMap<String, Object>> {
    if pages.is_empty() {
        bail!("no python HTML pages given");
    }
    let reader = Reader { dialect: PyDialect };
    let mut tree = Tree::default();
    for text in pages {
        for entry in reader.objects(&Page::parse(text))? {
            if entry.kind == "module" {
                tree.place(entry);
            }
        }
    }
    if tree.is_empty() {
        bail!("no mkdocstrings-python module pages among the inputs (div.doc-object.doc-module)");
    }
    tree.into_objects()
}
