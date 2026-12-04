//! The TypeScript dialect: reads one TypeDoc page into object entries, one per documented symbol,
//! with members nested and TypeScript specifics in `TsSig`.

use super::class_page::ClassPage;
use super::declaration::Declaration;
use super::element::Element;
use super::function_page::FunctionPage;
use super::page_header::PageHeader;
use super::page_kind::PageKind;
use super::ts_sig::TsSig;
use super::value_page::ValuePage;
use crate::base::html::{Dialect, Entry, Page};
use anyhow::Result;

/// Reads TypeDoc pages. The page's kind comes from its title, its members from `tsd-member`
/// sections, and getters and setters are merged into one property.
pub(crate) struct TypeScriptDialect;

impl Dialect for TypeScriptDialect {
    type Sig = TsSig;

    fn objects(&self, page: &Page) -> Result<Vec<Entry<TsSig>>> {
        let root = Element::new(page.root());
        let Some(header) = PageHeader::read(root) else {
            return Ok(vec![]);
        };
        let mut out = match header.kind {
            PageKind::Function => FunctionPage::new(root).entries(&header),
            PageKind::Variable | PageKind::TypeAlias => ValuePage::new(root).entries(&header),
            PageKind::Class | PageKind::Interface => ClassPage::new(root).class(&header),
            PageKind::Enum => ClassPage::new(root).enumeration(&header),
            PageKind::Namespace => {
                vec![Declaration(root).page_entry(&header, "namespace")]
            }
            PageKind::Module => vec![Declaration(root).page_entry(&header, "module")],
        };
        let package = Declaration(root).package();
        for entry in &mut out {
            entry.sig.package = package.clone();
        }
        Ok(out)
    }
}

#[cfg(test)]
#[path = "dialect.test.rs"]
mod tests;
