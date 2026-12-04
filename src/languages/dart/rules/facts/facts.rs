//! The facts both sides of one comparison expose to the rules, loaded once per rule check.

use super::hier::Hier;
use super::hit::Hit;
use super::scope::TypeTexts;
use super::side::Side;
use crate::ir::rule::SnapshotPair;
use anyhow::Result;
use rusqlite::Connection;

/// Everything the rules read, for the two sides of one comparison.
pub struct Facts {
    pub old: Side,
    pub new: Side,
    pub hier: Hier,
}

impl Facts {
    /// Loads both snapshots and the class hierarchy that spans them.
    pub fn load(conn: &Connection, pair: SnapshotPair) -> Result<Self> {
        let types = TypeTexts::load(conn)?;
        let old = Side::load(conn, pair.old, &types)?;
        let new = Side::load(conn, pair.new, &types)?;
        let hier = Hier::new(&[&old, &new]);
        Ok(Facts { old, new, hier })
    }

    /// Qualified names that are public on both sides.
    pub fn shared_public(&self) -> Vec<&String> {
        self.old
            .pubsym
            .iter()
            .filter(|q| self.new.pubsym.contains(*q))
            .collect()
    }

    /// A hit located at a symbol of the new snapshot.
    pub fn hit_at_new(&self, qualified_name: &str, detail: impl Into<String>) -> Hit {
        self.new.sym(qualified_name).hit(qualified_name, detail)
    }
}
