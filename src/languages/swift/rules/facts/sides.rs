//! Both public sides of one comparison, and the pairs of symbols that appear on both.

use super::change::Change;
use super::public::Public;
use super::side::Side;
use crate::ir::rule::SnapshotPair;
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;

/// The public API of the old and the new snapshot of one pair.
pub struct Sides {
    old: Side,
    new: Side,
}

impl Sides {
    /// Reads both public sides of a pair.
    pub fn load(conn: &Connection, pair: SnapshotPair) -> Result<Sides> {
        Ok(Sides {
            old: Side::load(conn, pair.old)?,
            new: Side::load(conn, pair.new)?,
        })
    }

    /// Symbols present on both sides, in qualified name order.
    pub fn paired(&self) -> Vec<Change<'_>> {
        self.old
            .symbols()
            .filter_map(|old| {
                self.new
                    .get(&old.qualified_name)
                    .map(|new| Change::between(old, new))
            })
            .collect()
    }

    /// Pairs of callables present on both sides.
    pub fn paired_callables(&self) -> Vec<Change<'_>> {
        self.paired()
            .into_iter()
            .filter(|c| c.new().is_callable())
            .collect()
    }

    /// Old symbols that the new side no longer has.
    pub fn removed(&self) -> Vec<&Public> {
        self.old
            .symbols()
            .filter(|old| !self.new.contains(&old.qualified_name))
            .collect()
    }

    /// Every public symbol of the new side.
    pub fn new_symbols(&self) -> Vec<&Public> {
        self.new.symbols().collect()
    }

    /// Whether the symbol with this name has the given kind on both sides.
    pub fn is_kind_on_both(&self, name: &str, kind: SymbolKind) -> bool {
        self.old.get(name).is_some_and(|p| p.is_kind(kind))
            && self.new.get(name).is_some_and(|p| p.is_kind(kind))
    }
}
