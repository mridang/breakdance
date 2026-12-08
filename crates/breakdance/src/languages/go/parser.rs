//! Entry points that read Go's HTML documentation into a snapshot. Each page names the generator
//! that wrote it, and the page is read by that generator's folder under `parsers`.

use super::convert::Conversion;
use super::parsers::{gopages, pkgsite};
use crate::adapters::InputFormat;
use crate::base::html::Page;
use crate::base::parser::LanguageParser;
use crate::model::Snapshot;
use anyhow::{Result, ensure};

/// The generator that wrote an HTML page, which decides how the page is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Generator {
    /// pkgsite, which serves the pkg.go.dev layout of package docs.
    Pkgsite,
    /// gopages, which renders the old godoc templates as static files.
    Gopages,
}

impl Generator {
    /// The generator a page's title names: gopages titles every page `<name> - GoPages`, and
    /// pkgsite titles its pages `<name> package - <path> - Go Packages`. Any other page, such as a
    /// template of gopages' `lib/godoc` or of the godoc server, names no generator, so it is none.
    pub(crate) fn of(page: &str) -> Option<Self> {
        let title = Page::parse(page).first_text("title").ok().flatten()?;
        if title.ends_with(" - GoPages") {
            Some(Self::Gopages)
        } else if title.ends_with(" - Go Packages") {
            Some(Self::Pkgsite)
        } else {
            None
        }
    }
}

/// The Go implementation of the language parser contract, accepting HTML input only.
pub struct GoParser;

impl LanguageParser for GoParser {
    /// Go accepts the HTML pages of Go's docs generators.
    fn formats(&self) -> &'static [InputFormat] {
        &[InputFormat::Html]
    }

    /// Parses one or more HTML pages into a Go snapshot.
    fn parse(&self, format: InputFormat, inputs: &[&str]) -> Result<Snapshot> {
        ensure!(
            self.formats().contains(&format),
            "go has no {format:?} input"
        );
        adapt_html(inputs)
    }
}

/// Parses one or more HTML pages of pkgsite or gopages into a snapshot. Each page is read by the
/// generator it names. A page that names no generator is skipped, as is a gopages page that is not
/// a package page, so a directory of gopages output reads as its packages only.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    ensure!(!pages.is_empty(), "no go HTML pages given");
    let mut packages = Vec::new();
    for text in pages {
        match Generator::of(text) {
            Some(Generator::Pkgsite) => packages.push(pkgsite::page::read(text)?),
            Some(Generator::Gopages) => packages.extend(gopages::page::read(text)?),
            None => {}
        }
    }
    ensure!(
        !packages.is_empty(),
        "no go package pages among the HTML pages"
    );
    Ok(Conversion::new(&packages).snapshot())
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "parser.test.rs"]
mod tests;
