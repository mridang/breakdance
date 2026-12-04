//! The Swift dialect: one entry per DocC page that documents a module or a symbol.

use super::element::Element;
use super::swift_sig::SwiftSig;
use super::symbol_page::SymbolPage;
use crate::base::html::{Dialect, Entry, Page};
use anyhow::Result;

/// Reads DocC pages, which are flat: one `main` per page and no object wrapper.
pub(crate) struct SwiftDialect;

impl Dialect for SwiftDialect {
    type Sig = SwiftSig;

    /// The page's entry, or nothing for a page that does not document a symbol.
    fn objects(&self, page: &Page) -> Result<Vec<Entry<SwiftSig>>> {
        Ok(SymbolPage::new(Element::new(page.root()))
            .entry()
            .into_iter()
            .collect())
    }
}

#[cfg(test)]
#[path = "dialect.test.rs"]
mod tests;
