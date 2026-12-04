//! What one page yields: its own object, the members and gaps its readers found, and the entry
//! that carries them.

use super::draft::Draft;
use super::rust_sig::{Notes, RustSig};
use crate::base::html::Entry;
use crate::model::Unresolved;

/// The members, gaps and re-exports found below a page's own object.
#[derive(Default)]
pub(crate) struct Found {
    pub(crate) members: Vec<Draft>,
    pub(crate) gaps: Vec<Unresolved>,
    /// (documented target id, public path it is re-exported as).
    pub(crate) reexports: Vec<(String, String)>,
}

impl Found {
    pub(crate) fn gap(&mut self, symbol: &str, reason: &str) {
        self.gaps.push(Unresolved {
            symbol: Some(symbol.to_string()),
            reason: reason.to_string(),
        });
    }
}

/// A page read in full: its own object and what was found beneath it.
pub(crate) struct Reading {
    pub(crate) own: Draft,
    pub(crate) found: Found,
}

impl Reading {
    /// The page's entry: the own object as its signature, the members beneath it, and the notes.
    pub(crate) fn into_entry(
        self,
        kind: &'static str,
        version: Option<String>,
        crate_root: bool,
    ) -> Entry<RustSig> {
        let Found {
            members,
            gaps,
            reexports,
        } = self.found;
        let mut top = RustSig::entry(kind, self.own);
        top.sig.notes = Notes {
            gaps,
            reexports,
            version,
            crate_root,
        };
        top.members = members
            .into_iter()
            .map(|d| RustSig::entry("member", d))
            .collect();
        top
    }
}
