//! One snapshot keyed by qualified name, with the ancestors of a symbol.

use crate::languages::php::rules::sym::*;
use std::collections::{BTreeMap, BTreeSet};

/// One snapshot keyed by qualified name.
pub(crate) struct Side {
    pub(crate) symbols: BTreeMap<String, Sym>,
}

impl Side {
    /// The facts of the symbol with the given qualified name, if the snapshot has it.
    pub(crate) fn get(&self, qualified: &str) -> Option<&Sym> {
        self.symbols.get(qualified)
    }

    /// Every ancestor of a symbol, through any depth (the transitive closure of its supertypes).
    pub(crate) fn ancestors(&self, qualified: &str) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        let mut stack = vec![qualified.to_string()];
        while let Some(current) = stack.pop() {
            let Some(sym) = self.get(&current) else {
                continue;
            };
            for supertype in &sym.supertypes {
                if out.insert(supertype.clone()) {
                    stack.push(supertype.clone());
                }
            }
        }
        out
    }
}
