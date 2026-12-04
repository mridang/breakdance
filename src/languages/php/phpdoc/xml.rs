//! The phpDocumentor `structure.xml` reader as objects. `Document` parses the file into an element
//! tree and `Project` wraps its `project` element. `Structure` builds the snapshot from them.
//! Every object wraps the element it reads: `Element` is the tree node, `Declaration` one
//! class-like, function or constant, `ClassSymbol`, `Method`, `Property`, `ClassConstant`,
//! `Function` and `Constant` the symbols they yield, `Callable` the shared signature, `Argument`
//! one parameter, and `Docs` and `Tag` the docblock.

mod argument;
mod callable;
mod class_constant;
mod class_symbol;
mod constant;
mod declaration;
mod declarations;
mod docs;
mod document;
mod element;
mod element_stack;
mod file;
mod function;
mod members;
mod method;
mod project;
mod property;
mod reference;
mod structure;
mod tag;

use crate::model::Snapshot;
use anyhow::Result;
use document::Document;
use structure::Structure;

/// Parse a phpDocumentor 3.10 `structure.xml` into a [`Snapshot`].
pub fn adapt_xml(input: &str) -> Result<Snapshot> {
    let document = Document::parse(input)?;
    Structure::new(&document).snapshot()
}
