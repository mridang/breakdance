//! Lookups on one side: its members, the declarations of a signature, and its supertype closure.

use super::{Member, Side, Sym};
use std::collections::HashSet;

impl Side {
    /// The members of `container` as seen from it (`jmem`): its own, then inherited ones.
    pub fn members(&self, container: &str) -> &[Member] {
        self.members
            .get(container)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// Whether `container` has a member with this signature.
    pub fn has_member(&self, container: &str, sig: &str) -> bool {
        self.declared
            .contains_key(&(container.to_string(), sig.to_string()))
    }

    /// The declaring ids of the members of `container` with this signature (the same signature can
    /// come from more than one declaration).
    pub fn declarations(&self, container: &str, sig: &str) -> &[String] {
        self.declared
            .get(&(container.to_string(), sig.to_string()))
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// Every symbol of this side, in load order.
    pub fn symbols(&self) -> &[Sym] {
        &self.syms
    }

    /// Every supertype the symbol reaches, directly or through other supertypes (`anc`).
    pub fn reaches(&self, qualified: &str) -> HashSet<String> {
        let mut seen: HashSet<String> = HashSet::new();
        let mut frontier: Vec<String> = self
            .get(qualified)
            .map(|s| s.supers.clone())
            .unwrap_or_default();
        while let Some(next) = frontier.pop() {
            if !seen.insert(next.clone()) {
                continue;
            }
            if let Some(sym) = self.get(&next) {
                frontier.extend(sym.supers.iter().cloned());
            }
        }
        seen
    }
}
