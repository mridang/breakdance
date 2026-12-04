//! The symbols of one snapshot, keyed by qualified name, and how two snapshots pair up.

use super::change::Change;
use super::member::Member;
use crate::ir::rule::Finding;
use crate::ir::schema::{self, SymbolRow};
use anyhow::Result;
use rusqlite::Connection;
use std::collections::BTreeMap;

/// Every symbol of one snapshot, keyed by qualified name.
pub(crate) struct Symbols(BTreeMap<String, SymbolRow>);

impl Symbols {
    /// Loads every symbol of one snapshot.
    pub(crate) fn load(conn: &Connection, snapshot: i64) -> Result<Self> {
        Ok(Self(
            schema::symbols_of(conn, snapshot)?
                .into_iter()
                .map(|row| (row.qualified_name.clone(), row))
                .collect(),
        ))
    }

    /// The symbol with this qualified name, when the snapshot has one.
    pub(crate) fn get(&self, name: &str) -> Option<Member<'_>> {
        self.0.get(name).map(Member::new)
    }

    /// True when the snapshot defines a symbol with this qualified name.
    pub(crate) fn contains(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }

    /// Each symbol of this snapshot paired with the symbol of the same qualified name in `new`.
    pub(crate) fn pairs<'a>(&'a self, new: &'a Symbols) -> Vec<Change<Member<'a>>> {
        self.0
            .values()
            .filter_map(|o| {
                new.0
                    .get(&o.qualified_name)
                    .map(|n| Change::pair(Member::new(o), Member::new(n)))
            })
            .collect()
    }

    /// Public members of this snapshot whose scope changed relative to `new`. `from_instance`
    /// picks the direction: instance to singleton when true, singleton to instance when false.
    pub(crate) fn scope_changes<'a>(
        &'a self,
        new: &'a Symbols,
        from_instance: bool,
    ) -> Vec<Change<Member<'a>>> {
        let from = if from_instance { "#" } else { "." };
        self.0
            .values()
            .map(Member::new)
            .filter(|o| o.is_public() && o.separator() == Some(from))
            .filter_map(|o| o.scope_twin(new).map(|n| Change::pair(o, n)))
            .collect()
    }

    /// Runs `check` on every pair and gathers the findings in pair order.
    pub(crate) fn each_pair<'a, F>(&'a self, new: &'a Symbols, check: F) -> Result<Vec<Finding>>
    where
        F: FnMut(Change<Member<'a>>) -> Result<Vec<Finding>>,
    {
        self.pairs(new)
            .into_iter()
            .map(check)
            .collect::<Result<Vec<Vec<Finding>>>>()
            .map(|found| found.concat())
    }
}
