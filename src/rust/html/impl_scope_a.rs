//! Rustdoc HTML conversion of impl_Scope_a, Acc, impl_Acc, Page.

use super::*;
use crate::model::{Symbol, Unresolved};
use scraper::Html;

impl<'a> Scope<'a> {
    pub(crate) fn with(&self, extra: &[String]) -> Scope<'a> {
        let mut s = self.clone();
        s.params.extend(extra.iter().cloned());
        s
    }
}

/// Symbols and gaps collected for the whole input.
#[derive(Default)]
pub(crate) struct Acc {
    pub(crate) symbols: Vec<Symbol>,
    pub(crate) unresolved: Vec<Unresolved>,
    /// (documented target id, public path it is re-exported as).
    pub(crate) reexports: Vec<(String, String)>,
}

impl Acc {
    pub(crate) fn gap(&mut self, symbol: &str, reason: &str) {
        self.unresolved.push(Unresolved {
            symbol: Some(symbol.to_string()),
            reason: reason.to_string(),
        });
    }
}

/// One parsed rustdoc page.
pub(crate) struct Page {
    pub(crate) doc: Html,
    /// `mod` for modules and the crate root, else rustdoc's item kind (`struct`, `fn`, ...).
    pub(crate) kind: String,
    pub(crate) is_crate: bool,
    /// The module path of a module page, or of the module that holds an item.
    pub(crate) module: String,
    /// The item's name (for a module page, its last path segment).
    pub(crate) name: String,
    /// The rustdoc version, from the `rustdoc-vars` meta tag.
    pub(crate) version: Option<String>,
}
