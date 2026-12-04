//! One entry of the input read as a symbol: its key, its module, its symbol record and the
//! relationships it starts.

use super::doc_path::DocPath;
use super::links::{Links, usr};
use super::swift_sig::SwiftSig;
use crate::base::html::Entry;
use crate::languages::swift::dump::{Availability, Doc, DocLine, Ident, KindInfo, Rel, Sym};

use std::collections::{BTreeMap, BTreeSet};

/// A page entry with the view the graphs need.
pub(super) struct PageSymbol<'a>(&'a Entry<SwiftSig>);

impl<'a> PageSymbol<'a> {
    pub(super) fn new(entry: &'a Entry<SwiftSig>) -> Self {
        Self(entry)
    }

    /// Whether the entry is a module page.
    pub(super) fn is_module(&self) -> bool {
        self.0.kind == "module"
    }

    /// The key of the entry's canonical URL.
    pub(super) fn url(&self) -> &str {
        self.0.sig.url.as_str()
    }

    /// The key of the entry, which stands in for a USR.
    pub(super) fn key(&self) -> String {
        self.path().key()
    }

    /// The module the entry belongs to.
    pub(super) fn module(&self) -> String {
        self.path().components().remove(0)
    }

    /// The symbol record of the entry, in the shape the converter reads.
    pub(super) fn sym(&self) -> Sym {
        let sig = &self.0.sig;
        let mut availability: Vec<Availability> = sig.platforms.clone();
        if sig.deprecated {
            availability.push(Availability {
                domain: "*".into(),
                introduced: None,
                unconditionally_deprecated: true,
            });
        }
        Sym {
            kind: KindInfo {
                identifier: self.0.kind.into(),
            },
            identifier: Ident {
                precise: usr(&self.key()),
            },
            path: self.path().components()[1..].to_vec(),
            decl: sig.decl.clone(),
            access: "public".into(),
            doc: self.0.docs.as_ref().map(|docs| Doc {
                lines: docs.lines().map(|l| DocLine { text: l.into() }).collect(),
            }),
            sig: None,
            generics: sig.generics.clone(),
            availability,
            ext_info: None,
            spi: None,
            outer_tparams: vec![],
        }
    }

    /// The relationships the entry starts.
    pub(super) fn relations(
        &self,
        by_url: &BTreeMap<String, String>,
        symbol_keys: &BTreeSet<String>,
    ) -> Vec<Rel> {
        Links::new(self.key(), self.path().components(), &self.0.sig).all(by_url, symbol_keys)
    }

    fn path(&self) -> &DocPath {
        &self.0.sig.path
    }
}
