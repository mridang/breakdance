//! The pkg.go.dev dialect: headings with their following blocks, then constant and variable blocks.

use super::constants::constant_values;
use super::entries::read_heading;
use super::header::package_identity;
use super::links::Links;
use crate::base::html::{Dialect, Entry, Extract, Page};
use scraper::ElementRef;

/// What a Go object keeps of its page blocks: its declaration, any further declaration blocks and
/// the links resolved while reading them. `data_kind` is the heading's original data-kind.
#[derive(Default)]
pub struct GoSig {
    pub data_kind: String,
    pub decl: Option<String>,
    pub extra: Vec<String>,
    pub links: Links,
}

/// The pkg.go.dev dialect.
pub struct GoDialect;

impl Dialect for GoDialect {
    type Sig = GoSig;

    /// Headings in document order, then one `value` entry per constant or variable block.
    fn objects(&self, page: &Page) -> anyhow::Result<Vec<Entry<GoSig>>> {
        let title = page.first_text("title")?.unwrap_or_default();
        let (path, _, _) = package_identity(page, &title)?;
        let mut objects = page.extract(&Extract {
            entries: "h3[data-kind], h4[data-kind]",
            build: &|h: ElementRef<'_>| read_heading(h, &path),
        })?;
        objects.extend(constant_values(page, &path)?);
        Ok(objects)
    }
}
