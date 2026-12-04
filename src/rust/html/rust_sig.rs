//! The Rust-specific payload of a rustdoc entry: the symbol read from the entry's page, and the
//! facts about the page itself.

use super::draft::Draft;
use crate::base::html::Entry;
use crate::model::Unresolved;

/// What a page says about itself, kept on the page's entry only.
#[derive(Default)]
pub(crate) struct Notes {
    /// Gaps found while reading the page.
    pub(crate) gaps: Vec<Unresolved>,
    /// (documented target id, public path it is re-exported as).
    pub(crate) reexports: Vec<(String, String)>,
    /// The rustdoc version of the page's `rustdoc-vars` meta tag.
    pub(crate) version: Option<String>,
    /// Whether the page is the crate root.
    pub(crate) crate_root: bool,
}

/// The typed signature of one rustdoc entry.
#[derive(Default)]
pub(crate) struct RustSig {
    /// The symbol the entry stands for, when its page yields one.
    pub(crate) draft: Option<Draft>,
    pub(crate) notes: Notes,
}

impl RustSig {
    /// An entry with no members whose signature is the given draft.
    pub(crate) fn entry(kind: &'static str, draft: Draft) -> Entry<RustSig> {
        let s = &draft.symbol;
        let mut e = Entry::new(kind, s.id.clone(), s.modifiers.clone(), RustSig::default());
        e.name = s.name.clone();
        e.docs = s.docs.clone();
        e.sig.draft = Some(draft);
        e
    }
}
