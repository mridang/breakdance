//! The facts both sides of one comparison expose to the rules, loaded once per rule check.

use super::hier::Hier;
use super::load::type_texts;
use super::side::Side;
use crate::ir::rule::SnapshotPair;
use anyhow::Result;
use rusqlite::Connection;

/// Everything the rules read, for the two sides of one comparison.
pub(super) struct Facts {
    pub(super) old: Side,
    pub(super) new: Side,
    pub(super) hier: Hier,
}

impl Facts {
    /// Loads both snapshots and the class hierarchy that spans them.
    pub(super) fn load(conn: &Connection, pair: SnapshotPair) -> Result<Self> {
        let types = type_texts(conn)?;
        let old = Side::load(conn, pair.old, &types)?;
        let new = Side::load(conn, pair.new, &types)?;
        let hier = Hier::new(&[&old, &new]);
        Ok(Facts { old, new, hier })
    }

    /// Qualified names that are public on both sides.
    pub(super) fn both(&self) -> Vec<&String> {
        self.old
            .pubsym
            .iter()
            .filter(|q| self.new.pubsym.contains(*q))
            .collect()
    }
}
