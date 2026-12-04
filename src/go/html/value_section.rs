//! A constants or variables section of a page, which holds one or more value blocks.

use super::value_block::ValueBlock;
use scraper::ElementRef;

/// A `Documentation-constants` or `Documentation-variables` section.
pub struct ValueSection<'a> {
    el: ElementRef<'a>,
}

impl<'a> ValueSection<'a> {
    /// Every constants and variables section, in document order.
    pub const SELECTOR: &'static str =
        "section.Documentation-constants, section.Documentation-variables";

    pub fn new(el: ElementRef<'a>) -> Self {
        Self { el }
    }

    /// Every preformatted block in the section, including ones nested inside it.
    pub fn blocks(&self) -> Vec<ValueBlock<'a>> {
        self.el
            .descendants()
            .filter_map(ElementRef::wrap)
            .filter(|e| e.value().name() == "pre")
            .map(ValueBlock::new)
            .collect()
    }
}
