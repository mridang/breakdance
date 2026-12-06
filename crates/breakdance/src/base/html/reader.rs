//! The reader every language implements: a dialect turns one rendered page into its documented
//! objects, each an entry with its members. Layouts are one way to write a dialect.

use super::entry::Entry;
use super::page::Page;
use anyhow::Result;

/// A language's reader. `objects` returns every object of the page that no other object contains,
/// each with its members read recursively.
pub trait Dialect {
    /// The language's parsed signature for one object.
    type Sig: Default;
    /// The objects of one rendered page, in document order.
    fn objects(&self, page: &Page) -> Result<Vec<Entry<Self::Sig>>>;
}

/// Runs one dialect over pages.
pub struct Reader<D: Dialect> {
    pub dialect: D,
}

impl<D: Dialect> Reader<D> {
    /// The objects of one page, as the dialect reads them.
    pub fn objects(&self, page: &Page) -> Result<Vec<Entry<D::Sig>>> {
        self.dialect.objects(page)
    }
}

#[cfg(test)]
#[path = "reader.test.rs"]
mod tests;
