//! Where an extracted value comes from: an attribute of the element or its collapsed text.

use super::text::collapse_whitespace;
use scraper::ElementRef;

/// Names where an extracted value is read from: an attribute of the element, or its text.
#[derive(Clone, Copy)]
pub enum Source {
    Attr(&'static str),
    Text,
}

impl Source {
    /// Reads the value from the element; a missing attribute reads as an empty string.
    pub fn read(self, element: ElementRef<'_>) -> String {
        match self {
            Self::Attr(name) => element.value().attr(name).unwrap_or("").to_string(),
            Self::Text => collapse_whitespace(&element.text().collect::<String>()),
        }
    }
}

#[cfg(test)]
#[path = "source.test.rs"]
mod tests;
