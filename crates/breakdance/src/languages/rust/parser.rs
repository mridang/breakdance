//! The entry point that reads the HTML pages stable `cargo doc` writes into a snapshot.

use super::convert::Conversion;
use super::page::RustPage;
use super::source_page::SourcePage;
use crate::model::Snapshot;
use anyhow::{Context, Result, ensure};

/// Converts the HTML pages stable `cargo doc` writes for one crate into a [`Snapshot`]. Pass every
/// `.html` file under `target/doc/<crate>/`; pages that are not rustdoc pages are skipped.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    let read: Vec<RustPage> = pages
        .iter()
        .filter_map(|text| RustPage::read(text))
        .collect();
    let sources: Vec<SourcePage> = pages
        .iter()
        .filter_map(|text| SourcePage::read(text))
        .collect();
    ensure!(
        !read.is_empty(),
        "rust: no rustdoc HTML pages in the input (pass the .html files `cargo doc` writes)"
    );
    let root = (read.iter().find(|page| page.is_root()))
        .context("rust: no crate root page (index.html) among the pages")?;
    Ok(Conversion::new(&read, &sources).snapshot(root))
}
