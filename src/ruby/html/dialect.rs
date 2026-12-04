//! The Ruby dialect: a YARD class or module page is one entry, with its constants, attributes and
//! methods as members.

use super::page::page;
use super::read_page::read_page;
use crate::base::html::{Dialect, Entry, Page};
use crate::ruby::dump::RbSig;
use anyhow::Result;

/// Reads YARD's default-template pages. The shared entry carries the kind, path, docstring, bases
/// and members; the signature carries what only Ruby has.
pub(crate) struct RubyDialect;

impl Dialect for RubyDialect {
    type Sig = RbSig;

    /// The class or module the page documents, or nothing for any other page.
    fn objects(&self, doc: &Page) -> Result<Vec<Entry<RbSig>>> {
        let Some((kind, name)) = page(doc) else {
            return Ok(vec![]);
        };
        Ok(vec![read_page(doc, kind, &name)?])
    }
}
