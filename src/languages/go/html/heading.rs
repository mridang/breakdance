//! One page heading, the `h3` or `h4` that names a type, function, method or other object.

use super::go_sig::GoSig;
use super::links::Links;
use crate::base::html::{Entry, Source};
use scraper::ElementRef;

/// A heading element with its `data-kind` and its id, which is the object's path.
pub struct Heading<'a> {
    pub(super) el: ElementRef<'a>,
}

impl<'a> Heading<'a> {
    /// Every heading that names an object, in document order.
    pub const SELECTOR: &'static str = "h3[data-kind], h4[data-kind]";

    pub fn new(el: ElementRef<'a>) -> Self {
        Self { el }
    }

    /// The object as an entry: its kind, its path and the blocks that follow it.
    pub fn entry(&self, own: &str) -> Entry<GoSig> {
        let mut links = Links::new();
        let following = self.following(own, &mut links);
        let data_kind = Source::Attr("data-kind").read(self.el);
        let kind = Self::kind_of(&data_kind);
        let sig = GoSig {
            data_kind,
            decl: following.decl,
            extra: following.extra,
            links,
        };
        let path = Source::Attr("id").read(self.el);
        let mut entry = Entry::new(kind, path, vec![], sig);
        entry.docs = Some(following.docs);
        entry
    }

    /// The entry kind a `data-kind` reads as; anything but a function, method or type is unknown.
    fn kind_of(data_kind: &str) -> &'static str {
        match data_kind {
            "function" => "function",
            "method" => "method",
            "type" => "type",
            _ => "unknown",
        }
    }
}
