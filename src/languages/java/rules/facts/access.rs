//! Supertype closure of one side: every supertype a symbol reaches.

use super::Side;
use std::collections::HashSet;
use std::iter::once;

impl Side {
    /// Every supertype the symbol reaches, directly or through other supertypes (`anc`).
    pub fn reaches(&self, qualified: &str) -> HashSet<String> {
        self.closure(self.supertypes_named(qualified), HashSet::new())
    }

    /// The direct supertypes the symbol with this qualified name lists, in source order.
    fn supertypes_named(&self, qualified: &str) -> Vec<String> {
        self.get(qualified)
            .map(|s| s.supers.clone())
            .unwrap_or_default()
    }

    /// Walks the `pending` supertypes and the ones they lead to, collecting every name seen in
    /// `seen`. A name already seen is skipped, so a cycle ends the walk.
    fn closure(&self, pending: Vec<String>, seen: HashSet<String>) -> HashSet<String> {
        match pending.split_first() {
            None => seen,
            Some((next, rest)) if seen.contains(next) => self.closure(rest.to_vec(), seen),
            Some((next, rest)) => {
                let pending: Vec<String> = rest
                    .iter()
                    .cloned()
                    .chain(self.supertypes_named(next))
                    .collect();
                let seen: HashSet<String> = seen.into_iter().chain(once(next.clone())).collect();
                self.closure(pending, seen)
            }
        }
    }
}
