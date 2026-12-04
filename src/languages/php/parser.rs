//! phpDocumentor input: the `structure.xml` its bundled `xml` template writes
//! (`php phpDocumentor.phar -d lib -t out --template=xml`, phpDocumentor 3.10.0), the default PHP
//! input, and the HTML pages `phpdoc -t out` writes: a page per class (`classes/Ns-Cls.html`) and
//! file pages (`files/*.html`) for the namespace-level functions.
//!
//! The XML has no native types: a parameter's type is its `<type>`, a return is the `@return`
//! type, and a member with `<inherited_from>` is left to the class that declares it. The HTML
//! shows native types, and no docblock type beyond the one tag a summary line may hold.

use super::convert::Conversion;
use super::page::Page;
use super::xml::Xml;
use crate::model::Snapshot;
use anyhow::{Result, ensure};

/// Parses a phpDocumentor 3.10 `structure.xml` into a snapshot.
pub fn adapt_xml(input: &str) -> Result<Snapshot> {
    Ok(Conversion::structure(&Xml::parse(input)?))
}

/// Parses phpDocumentor HTML pages into a snapshot. Every page must be a class page that names
/// its class and members, or a file page whose functions are named.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    ensure!(
        !pages.is_empty(),
        "php HTML input needs at least one class or file page"
    );
    let read: Vec<Page> = pages.iter().map(|text| Page::read(text)).collect();
    read.iter()
        .enumerate()
        .try_for_each(|(at, page)| page.check(at + 1))?;
    Ok(Conversion::pages(&read))
}
