//! Declarative extraction: a CSS selector paired with a function that builds one entry per match.

use super::page::Page;
use anyhow::Result;
use scraper::ElementRef;

/// Pairs a CSS selector with a function that builds one entry from each matched element.
pub struct Extract<'a, T> {
    pub entries: &'a str,
    pub build: &'a dyn Fn(ElementRef<'_>) -> T,
}

impl Page {
    /// Runs the extraction against the page and collects one entry per matched element.
    pub fn extract<T>(&self, extract: &Extract<'_, T>) -> Result<Vec<T>> {
        Ok(self
            .select(extract.entries)?
            .into_iter()
            .map(|element| (extract.build)(element))
            .collect())
    }
}
