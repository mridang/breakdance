//! One preformatted constant or variable block, with the paragraphs that document it.

use super::go_sig::GoSig;
use super::links::Links;
use super::rendered::Rendered;
use crate::base::html::Entry;
use scraper::ElementRef;

/// A `pre` block that declares constants or variables.
pub struct ValueBlock<'a> {
    pre: ElementRef<'a>,
}

impl<'a> ValueBlock<'a> {
    pub fn new(pre: ElementRef<'a>) -> Self {
        Self { pre }
    }

    /// The block as a `value` entry: its declaration, and the paragraphs that follow it before the
    /// next block.
    pub fn entry(&self, path: &str) -> Entry<GoSig> {
        let mut links = Links::new();
        let decl = Rendered::new(self.pre).flatten(path, &mut links);
        let docs = self
            .pre
            .next_siblings()
            .filter_map(ElementRef::wrap)
            .take_while(|s| s.value().name() != "pre")
            .filter(|s| s.value().name() == "p")
            .map(|p| Rendered::new(p).text(path, &mut links))
            .collect::<Vec<_>>()
            .join("\n\n");
        let sig = GoSig {
            data_kind: String::new(),
            decl: Some(decl),
            extra: vec![],
            links,
        };
        let mut entry = Entry::new("value", String::new(), vec![], sig);
        entry.docs = Some(docs);
        entry
    }
}
