//! The DocFX dialect: one entry per type page, members nested in it.

use super::class_page::ClassPage;
use super::sig::Item;
use crate::base::html::{Dialect, Page};
use anyhow::Result;

/// Reads DocFX `docfx build` pages; namespace, toc and index pages have no objects.
pub(crate) struct Docfx;

impl Dialect for Docfx {
    type Sig = super::sig::Sig;

    fn objects(&self, page: &Page) -> Result<Vec<Item>> {
        Ok(ClassPage::find(page)
            .and_then(|c| c.entry())
            .into_iter()
            .collect())
    }
}
