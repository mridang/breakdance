//! The Ruby dialect: a YARD class or module page is one entry whose signature is the YARD object.

use super::page::page;
use super::read_page::read_page;
use crate::base::html::{Dialect, Entry, Page};
use crate::ruby::dump::YObj;
use anyhow::Result;

/// Reads YARD's default-template pages. The object keeps its YARD shape in `sig` so the converter
/// sees exactly what the JSON dump gives.
pub(crate) struct RubyDialect;

impl Dialect for RubyDialect {
    type Sig = YObj;

    /// The class or module the page documents, or nothing for any other page.
    fn objects(&self, doc: &Page) -> Result<Vec<Entry<YObj>>> {
        let Some((kind, name)) = page(doc) else {
            return Ok(vec![]);
        };
        let obj = read_page(doc, kind, &name)?;
        Ok(vec![Entry::new(kind, name, vec![], obj)])
    }
}
