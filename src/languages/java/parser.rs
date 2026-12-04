//! Entry points that read Java input, the HTML pages `javadoc -d` writes, into a snapshot.

use super::convert::Conversion;
use super::page::{ClassPage, Constants};
use crate::adapters::InputFormat;
use crate::base::html::{Node, Page};
use crate::base::parser::LanguageParser;
use crate::model::Snapshot;
use anyhow::{Result, ensure};

/// The Java implementation of the language parser contract, accepting javadoc HTML.
pub struct JavaParser;

impl LanguageParser for JavaParser {
    /// Java accepts the javadoc HTML pages.
    fn formats(&self) -> &'static [InputFormat] {
        &[InputFormat::Html]
    }

    /// Parses one or more HTML pages into a Java snapshot.
    fn parse(&self, format: InputFormat, inputs: &[&str]) -> Result<Snapshot> {
        ensure!(
            self.formats().contains(&format),
            "java has no {format:?} input"
        );
        adapt_html(inputs)
    }
}

/// Parses the pages `javadoc -d` writes (a class page per type, and `constant-values.html`) into
/// a snapshot. Other pages are skipped. A type link is named by the package its `title` gives and
/// the file it points at; the modifiers and supertypes javadoc leaves implicit are filled in; and
/// constant values come from the constants page when it is among the inputs. Docs are the
/// rendered text, so tags javadoc does not render, and parameter annotations, are missing.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    let parsed: Vec<Page> = pages.iter().map(|page| Page::parse(page)).collect();
    let roots: Vec<Node<'_>> = parsed.iter().map(|page| Node(page.root())).collect();
    let classes: Vec<ClassPage> = roots
        .iter()
        .filter_map(|root| ClassPage::read(*root))
        .collect();
    ensure!(
        !classes.is_empty(),
        "no javadoc class pages in the java HTML input"
    );
    Ok(Conversion::new(&classes, Constants::read(&roots)).snapshot())
}
