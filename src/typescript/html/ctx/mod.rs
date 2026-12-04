//! Builds symbols from the object entries the TypeScript dialect reads: pages, classes, members,
//! callables and properties, all on the HTML context that knows every page and every used id.

use crate::model::{Symbol, Unresolved};
use std::collections::HashSet;

mod base;
mod callable;
mod classes;
mod pages;
mod props;

/// The symbols built so far, with the ids in use and the notes that could not become symbols.
pub(crate) struct HtmlCtx {
    /// Ids of every page, so a link to a known page is internal.
    pub(crate) known: HashSet<String>,
    /// Ids already given to a symbol.
    pub(crate) used: HashSet<String>,
    pub(crate) out: Vec<Symbol>,
    pub(crate) unresolved: Vec<Unresolved>,
}
