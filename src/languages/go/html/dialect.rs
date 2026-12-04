//! The pkg.go.dev dialect: headings with the blocks that follow them, then constant and variable
//! blocks.

use super::go_sig::GoSig;
use super::heading::Heading;
use super::value_section::ValueSection;
use crate::base::html::{Dialect, Entry, Page};

/// The pkg.go.dev dialect, reading objects against the import path of the page's package.
pub struct GoDialect {
    pub path: String,
}

impl Dialect for GoDialect {
    type Sig = GoSig;

    /// Headings in document order, then one `value` entry per constant or variable block.
    fn objects(&self, page: &Page) -> anyhow::Result<Vec<Entry<GoSig>>> {
        let mut objects: Vec<Entry<GoSig>> = page
            .select(Heading::SELECTOR)?
            .into_iter()
            .map(|el| Heading::new(el).entry(&self.path))
            .collect();
        for section in page.select(ValueSection::SELECTOR)? {
            for block in ValueSection::new(section).blocks() {
                objects.push(block.entry(&self.path));
            }
        }
        Ok(objects)
    }
}
