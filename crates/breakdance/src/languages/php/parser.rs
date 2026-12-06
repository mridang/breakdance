//! phpDocumentor HTML input: the pages `phpdoc -d src -t out` writes, read from `out/classes` and
//! `out/files`. A page per class (`classes/Ns-Cls.html`) and file pages (`files/*.html`) for the
//! namespace-level functions.
//!
//! The HTML shows native types, and no docblock type beyond the one tag a summary line may hold.

use super::convert::Conversion;
use super::page::Page;
use crate::model::Snapshot;
use anyhow::{Result, ensure};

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
