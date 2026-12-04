//! A symbol read from a page before its Rust extras are written into it.

use super::extras::Extras;
use super::rust_sig::RustSig;
use crate::base::html::Entry;
use crate::model::Symbol;

/// One symbol with its Rust extras still typed.
pub(crate) struct Draft {
    pub(crate) symbol: Symbol,
    pub(crate) extras: Extras,
}

impl Draft {
    pub(crate) fn new(symbol: Symbol) -> Self {
        Self {
            symbol,
            extras: Extras::default(),
        }
    }

    /// The finished symbol, with the extras built into its `ext` map.
    pub(crate) fn finish(mut self) -> Symbol {
        self.symbol.ext = self.extras.ext();
        self.symbol
    }

    /// The drafts an entry stands for, in output order: a module's members come before the
    /// module itself, every other object's own draft comes first.
    pub(crate) fn of_entry(entry: Entry<RustSig>) -> Vec<Draft> {
        let own = entry.sig.draft;
        let rest = entry.members.into_iter().filter_map(|m| m.sig.draft);
        if entry.kind == "mod" {
            rest.chain(own).collect()
        } else {
            own.into_iter().chain(rest).collect()
        }
    }
}
