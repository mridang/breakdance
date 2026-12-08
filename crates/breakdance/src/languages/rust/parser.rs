//! The entry point that reads the HTML pages stable `cargo doc` writes into a snapshot.

use super::convert::Conversion;
use super::parsers::rustdoc::page::RustPage;
use super::parsers::rustdoc::source_page::SourcePage;
use crate::model::Snapshot;
use anyhow::{Context, Result, ensure};

/// The generator that wrote an HTML page, which decides which reader takes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Generator {
    /// `cargo doc`, whose pages carry a `generator` meta tag that names rustdoc.
    Rustdoc,
}

impl Generator {
    /// The generator a page names in its `generator` meta tag, or none when the page names one
    /// this language does not read.
    pub(crate) fn of(page: &str) -> Option<Self> {
        (page.contains("name=\"generator\"") && page.contains("content=\"rustdoc\""))
            .then_some(Self::Rustdoc)
    }
}

/// Converts the HTML pages stable `cargo doc` writes for one crate into a [`Snapshot`]. Pass every
/// `.html` file under `target/doc/<crate>/`; pages that are not rustdoc pages are skipped.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    let read: Vec<RustPage> = pages
        .iter()
        .filter(|text| Generator::of(text) == Some(Generator::Rustdoc))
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
