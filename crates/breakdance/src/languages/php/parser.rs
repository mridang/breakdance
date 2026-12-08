//! phpDocumentor HTML input: the pages `phpdoc -d src -t out` writes, read from `out/classes` and
//! `out/files`. A page per class (`classes/Ns-Cls.html`) and file pages (`files/*.html`) for the
//! namespace-level functions.
//!
//! The HTML shows native types, and no docblock type beyond the one tag a summary line may hold.
//! phpDocumentor's index pages (the landing page, graphs, indices, namespaces, packages and
//! reports) describe no class, file or function, so they are skipped rather than refused.

use super::convert::Conversion;
use super::parsers::phpdocumentor::page::Page;
use crate::model::Snapshot;
use anyhow::{Result, ensure};

/// The generator that wrote an HTML page, which decides how the page is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Generator {
    /// `phpdoc -d src -t out`, which writes a page per class and per file.
    PhpDocumentor,
}

impl Generator {
    /// The generator a page's markers name. phpDocumentor's pages carry `phpdocumentor-` classes,
    /// such as `phpdocumentor-signature`. phpDocumentor is the only generator PHP reads, so every
    /// page is read as its.
    pub(crate) fn of(_page: &str) -> Self {
        Self::PhpDocumentor
    }
}

/// Parses phpDocumentor HTML pages into a snapshot. Every class or file page must name its class
/// and members, or its functions; pages that describe no code are skipped.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    ensure!(
        !pages.is_empty(),
        "php HTML input needs at least one class or file page"
    );
    let read: Vec<(usize, Page)> = pages
        .iter()
        .enumerate()
        .map(|(at, text)| {
            let page = match Generator::of(text) {
                Generator::PhpDocumentor => Page::read(text),
            };
            (at + 1, page)
        })
        .filter(|(_, page)| page.describes_code())
        .collect();
    ensure!(
        !read.is_empty(),
        "php HTML input needs at least one class or file page"
    );
    read.iter()
        .try_for_each(|(number, page)| page.check(*number))?;
    let pages: Vec<Page> = read.into_iter().map(|(_, page)| page).collect();
    Ok(Conversion::pages(&pages))
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "parser.test.rs"]
mod tests;
