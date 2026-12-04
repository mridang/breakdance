//! The Ruby dialect: a YARD class or module page is one entry, with its constants, attributes and
//! methods as members.

use super::yard_page::YardPage;
use crate::base::html::{Dialect, Entry, Page};
use crate::languages::ruby::dump::RbSig;
use anyhow::Result;

/// Reads YARD's default-template pages. The shared entry carries the kind, path, docstring, bases
/// and members; the signature carries what only Ruby has.
pub(crate) struct RubyDialect;

impl Dialect for RubyDialect {
    type Sig = RbSig;

    /// The class or module the page documents, or nothing for any other page.
    fn objects(&self, doc: &Page) -> Result<Vec<Entry<RbSig>>> {
        Ok(match YardPage::new(doc).class()? {
            Some(class) => vec![class.entry()],
            None => vec![],
        })
    }
}
