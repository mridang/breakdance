//! One snapshot of the store, keyed by qualified name, with the ancestors of its symbols.

use crate::ir::schema::symbols_of;
use crate::languages::php::rules::facts::symbol::Symbol;
use anyhow::Result;
use rusqlite::Connection;
use std::collections::{BTreeMap, BTreeSet};

/// One snapshot keyed by qualified name.
#[derive(Debug, Clone)]
pub(crate) struct Snapshot {
    symbols: BTreeMap<String, Symbol>,
}

impl Snapshot {
    /// Reads one snapshot from the store into the facts the rules compare.
    pub(crate) fn load(conn: &Connection, snapshot: i64) -> Result<Self> {
        let symbols = symbols_of(conn, snapshot)?
            .into_iter()
            .map(|row| Ok((row.qualified_name.clone(), Symbol::read(conn, row)?)))
            .collect::<Result<BTreeMap<String, Symbol>>>()?;
        Ok(Snapshot { symbols })
    }

    /// The symbol with the given qualified name, if the snapshot has it.
    pub(crate) fn symbol(&self, qualified: &str) -> Option<&Symbol> {
        self.symbols.get(qualified)
    }

    /// True when the snapshot has a symbol with the given qualified name.
    pub(crate) fn contains(&self, qualified: &str) -> bool {
        self.symbols.contains_key(qualified)
    }

    /// Every symbol of the snapshot, in qualified-name order.
    pub(crate) fn iter(&self) -> impl Iterator<Item = (&String, &Symbol)> {
        self.symbols.iter()
    }

    /// The symbol that contains the given one, if the snapshot has it.
    pub(crate) fn parent_of(&self, symbol: &Symbol) -> Option<&Symbol> {
        symbol.parent.as_deref().and_then(|p| self.symbol(p))
    }

    /// Every ancestor of a symbol through any depth: the transitive closure of its supertypes.
    pub(crate) fn ancestors(&self, qualified: &str) -> BTreeSet<String> {
        self.climb(vec![qualified.to_string()], BTreeSet::new())
    }

    /// Walks one more level of supertypes from the frontier, keeping only the ancestors not found
    /// yet, so a cycle of supertypes ends the walk.
    fn climb(&self, frontier: Vec<String>, found: BTreeSet<String>) -> BTreeSet<String> {
        let fresh: BTreeSet<String> = frontier
            .iter()
            .filter_map(|q| self.symbol(q))
            .flat_map(|sym| sym.supertypes.iter().cloned())
            .filter(|t| !found.contains(t))
            .collect();
        if fresh.is_empty() {
            return found;
        }
        let found: BTreeSet<String> = found.union(&fresh).cloned().collect();
        self.climb(fresh.into_iter().collect(), found)
    }
}
