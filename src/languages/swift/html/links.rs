//! The relationships one entry starts: its membership in its parent, its requirement, and its
//! supertypes.

use super::swift_sig::SwiftSig;
use crate::languages::swift::dump::Rel;
use std::collections::{BTreeMap, BTreeSet};

/// The links of one entry, read from its key, its components and its signature.
pub(super) struct Links<'a> {
    key: String,
    parts: Vec<String>,
    sig: &'a SwiftSig,
}

impl<'a> Links<'a> {
    pub(super) fn new(key: String, parts: Vec<String>, sig: &'a SwiftSig) -> Self {
        Self { key, parts, sig }
    }

    /// The relationships of the entry. A supertype link that resolves to an input page targets
    /// it, and the rest keep the text as a fallback.
    pub(super) fn all(
        &self,
        by_url: &BTreeMap<String, String>,
        symbol_keys: &BTreeSet<String>,
    ) -> Vec<Rel> {
        let mut rels = Vec::new();
        if self.parts.len() > 2 {
            let parent = self.parts[..self.parts.len() - 1].join("/");
            if symbol_keys.contains(&parent) {
                rels.push(self.rel("memberOf", &parent, None));
                if let Some(req) = self.sig.requirement {
                    rels.push(self.rel(req.relationship(), &parent, None));
                }
            }
        }
        for sup in &self.sig.supers {
            let resolved = sup.link.as_ref().and_then(|l| by_url.get(l.as_str()));
            rels.push(match resolved {
                Some(target) => self.rel(sup.relation, target, None),
                None => self.rel(sup.relation, &sup.text, Some(sup.text.clone())),
            });
        }
        rels
    }

    /// A relationship from this entry to the target key.
    fn rel(&self, kind: &str, target: &str, fallback: Option<String>) -> Rel {
        Rel {
            kind: kind.into(),
            source: usr(&self.key),
            target: usr(target),
            fallback,
        }
    }
}

/// The synthetic identifier of a page, `html:<key>`, which stands in for a USR.
pub(super) fn usr(key: &str) -> String {
    format!("html:{key}")
}
