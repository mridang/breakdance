//! Entry point that reads one or more TypeDoc HTML pages into a TypeScript snapshot. The TypeScript
//! dialect reads one page into object entries: each declaration page's kind comes from its title,
//! and its members come from the `tsd-member` sections it lists.

use super::class_page;
use super::convert;
use super::declaration::Declaration;
use super::function_page;
use super::model::{PageHeader, PageKind, TsSig};
use super::namespace_page;
use super::node::Element;
use super::value_page;
use crate::base::html::{Dialect, Entry, Page, Reader};
use crate::model::Snapshot;
use anyhow::{Result, bail};

/// Reads TypeDoc pages. The page's kind comes from its title, its members from `tsd-member`
/// sections, and getters and setters are merged into one property.
pub(crate) struct TypeScriptDialect;

impl Dialect for TypeScriptDialect {
    type Sig = TsSig;

    /// The objects of one TypeDoc page, each carrying the page's package title.
    fn objects(&self, page: &Page) -> Result<Vec<Entry<TsSig>>> {
        let root = Element::new(page.root());
        let Some(header) = PageHeader::read(root) else {
            return Ok(vec![]);
        };
        let entries = match header.kind {
            PageKind::Function => function_page::entries(root, &header),
            PageKind::Variable | PageKind::TypeAlias => value_page::entries(root, &header),
            PageKind::Class | PageKind::Interface => class_page::class(root, &header),
            PageKind::Enum => class_page::enumeration(root, &header),
            PageKind::Namespace => namespace_page::entries(root, &header, "namespace"),
            PageKind::Module => namespace_page::entries(root, &header, "module"),
        };
        let package = Declaration(root).package();
        Ok(entries
            .into_iter()
            .map(|entry| Entry {
                sig: TsSig {
                    package: package.clone(),
                    ..entry.sig
                },
                ..entry
            })
            .collect())
    }
}

/// Parses one or more TypeDoc HTML pages into a snapshot, failing when no declaration page is among
/// them.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    let reader = Reader {
        dialect: TypeScriptDialect,
    };
    let read = pages
        .iter()
        .map(|text| reader.objects(&Page::parse(text)))
        .collect::<Result<Vec<_>>>()?;
    let pages: Vec<Vec<Entry<TsSig>>> = read
        .into_iter()
        .filter(|objects| !objects.is_empty())
        .collect();
    if pages.is_empty() {
        bail!("no TypeDoc declaration page found; give the directory written by `typedoc --html`");
    }
    Ok(convert::snapshot(&pages))
}

#[cfg(test)]
#[path = "parser.test.rs"]
mod tests;
