//! The rustdoc dialect: reads one rendered page into an entry whose members are the page's fields,
//! variants, methods and impl members.

use super::*;
use crate::base::html::{Dialect, Entry, Page as Doc};
use crate::model::{Symbol, Unresolved};
use anyhow::Result;

/// A rustdoc object's signature: the symbol it reads as, plus what only the page head can say.
#[derive(Default)]
pub(crate) struct RustSig {
    /// The symbol read from the object; none for a page kind that yields no symbol.
    pub(crate) symbol: Option<Symbol>,
    /// Gaps found while reading the page; set on the page's own entry only.
    pub(crate) unresolved: Vec<Unresolved>,
    /// (documented target id, public path it is re-exported as); set on the page's entry only.
    pub(crate) reexports: Vec<(String, String)>,
    /// The rustdoc version of the page's `rustdoc-vars` meta tag.
    pub(crate) version: Option<String>,
    /// Whether the page is the crate root; set on the page's entry only.
    pub(crate) crate_root: bool,
}

/// The rustdoc HTML dialect.
pub(crate) struct RustDialect;

impl Dialect for RustDialect {
    type Sig = RustSig;

    fn objects(&self, page: &Doc) -> Result<Vec<Entry<RustSig>>> {
        let Some(head) = Page::parse(page) else {
            return Ok(vec![]);
        };
        let krate = head.module.split("::").next().unwrap_or("").to_string();
        let mut acc = Acc::default();
        if head.kind == "mod" {
            module(&head, &mut acc, &krate);
        } else if ITEM_KINDS.contains(&head.kind.as_str()) {
            item(&head, &mut acc, &krate);
        }
        Ok(vec![entry_of(&head, acc)])
    }
}
