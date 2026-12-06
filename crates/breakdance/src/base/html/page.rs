//! A parsed HTML document that can be queried with CSS selectors and read as text.

use super::source::Source;
use anyhow::{Result, anyhow};
use scraper::{ElementRef, Html, Selector};

/// A parsed HTML document that can be queried with CSS selectors.
pub struct Page {
    document: Html,
}

impl Page {
    /// Parses an HTML document from text; malformed markup is tolerated by the parser.
    pub fn parse(text: &str) -> Self {
        Self {
            document: Html::parse_document(text),
        }
    }

    /// The root element of the document, the parent of every other element.
    pub fn root(&self) -> ElementRef<'_> {
        self.document.root_element()
    }

    /// Returns every element matching the CSS selector, or an error when the selector is invalid.
    pub fn select(&self, css: &str) -> Result<Vec<ElementRef<'_>>> {
        let selector =
            Selector::parse(css).map_err(|e| anyhow!("invalid selector {css}: {e:?}"))?;
        Ok(self.document.select(&selector).collect())
    }

    /// Returns the whitespace-collapsed text of the first match, or none when nothing matches.
    pub fn first_text(&self, css: &str) -> Result<Option<String>> {
        Ok(self
            .select(css)?
            .first()
            .map(|element| Source::Text.read(*element)))
    }
}
