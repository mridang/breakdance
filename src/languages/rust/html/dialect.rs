//! The rustdoc dialect: reads one rendered page into one entry. The entry's signature is the
//! page's own symbol, and its members are the symbols the page lists beneath it.

use super::head::Head;
use super::item_kind::ItemKind;
use super::item_page::ItemPage;
use super::module_page::ModulePage;
use super::rust_sig::RustSig;
use crate::base::html::{Dialect, Entry, Page as Doc};
use anyhow::Result;

/// The rustdoc HTML dialect.
pub(crate) struct RustDialect;

impl Dialect for RustDialect {
    type Sig = RustSig;

    fn objects(&self, page: &Doc) -> Result<Vec<Entry<RustSig>>> {
        let Some(head) = Head::parse(page) else {
            return Ok(vec![]);
        };
        let entry = if head.is_module() {
            ModulePage::new(head).entry()
        } else if let Some(kind) = ItemKind::of(head.kind()) {
            ItemPage::new(head, kind).entry()
        } else {
            head.bare_entry()
        };
        Ok(vec![entry])
    }
}

#[cfg(test)]
#[path = "dialect.test.rs"]
mod tests;
