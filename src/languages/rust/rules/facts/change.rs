//! The two snapshots of one comparison, and the symbols they pair up.

use std::collections::HashMap;

use anyhow::Result;
use rusqlite::Connection;

use crate::ir::rule::SnapshotPair;

use super::{Member, Side, Symbol, SymbolPair};

/// One comparison: the old snapshot and the new snapshot, read as the Rust rules see them.
pub struct Change {
    old: Side,
    new: Side,
}

impl Change {
    /// Loads both sides of the comparison from the database.
    pub fn load(conn: &Connection, pair: SnapshotPair) -> Result<Change> {
        Ok(Change {
            old: Side::load(conn, pair.old)?,
            new: Side::load(conn, pair.new)?,
        })
    }

    /// The old snapshot.
    pub fn old(&self) -> &Side {
        &self.old
    }

    /// The new snapshot.
    pub fn new(&self) -> &Side {
        &self.new
    }

    /// Every symbol public on both sides, paired by qualified name.
    pub fn public_pairs(&self) -> Vec<SymbolPair<'_>> {
        self.old
            .symbols()
            .iter()
            .filter(|old| old.is_public())
            .filter_map(|old| {
                self.new
                    .symbol(old.qualified())
                    .filter(|new| new.is_public())
                    .map(|new| SymbolPair { old, new })
            })
            .collect()
    }

    /// The public pairs whose old symbol is one of `kinds`.
    pub fn pairs(&self, kinds: &[&str]) -> Vec<SymbolPair<'_>> {
        self.public_pairs()
            .into_iter()
            .filter(|pair| kinds.contains(&pair.old.kind()))
            .collect()
    }

    /// The new public symbols of one of `kinds` that the old snapshot does not have.
    pub fn added(&self, kinds: &[&str]) -> Vec<&Symbol> {
        self.new
            .symbols()
            .iter()
            .filter(|s| kinds.contains(&s.kind()) && s.is_public())
            .filter(|s| !self.old.contains(s.qualified()))
            .collect()
    }

    /// The new symbols of one of `kinds` that were deprecated between the snapshots.
    pub fn newly_deprecated(&self, kinds: &[&str]) -> Vec<&Symbol> {
        self.pairs(kinds)
            .into_iter()
            .filter(|pair| pair.newly_deprecated())
            .map(|pair| pair.new)
            .collect()
    }

    /// The new symbols that a public old symbol became, when they are crate-visible only.
    pub fn narrowed_to_internal(&self) -> Vec<&Symbol> {
        self.old
            .symbols()
            .iter()
            .filter(|old| old.is_public())
            .filter_map(|old| self.new.symbol(old.qualified()))
            .filter(|new| new.is_internal())
            .collect()
    }

    /// Every member of a public container on both sides, read from the new snapshot. The
    /// container is one of `containers`.
    pub fn members_of(&self, containers: &[&str]) -> Vec<Member<'_>> {
        let by_name: HashMap<&str, SymbolPair<'_>> = self
            .pairs(containers)
            .into_iter()
            .map(|pair| (pair.new.qualified(), pair))
            .collect();
        self.new
            .symbols()
            .iter()
            .filter_map(|symbol| {
                let container = by_name.get(symbol.parent()?)?;
                Some(Member {
                    container: *container,
                    symbol,
                })
            })
            .collect()
    }

    /// The members of `containers` that the old snapshot does not have.
    pub fn added_members(&self, containers: &[&str]) -> Vec<Member<'_>> {
        self.members_of(containers)
            .into_iter()
            .filter(|member| !self.old.contains(member.symbol.qualified()))
            .collect()
    }
}
