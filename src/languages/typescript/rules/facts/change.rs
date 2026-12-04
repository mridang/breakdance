//! The two sides of one comparison, and the pairing of their members the rules work over.

use super::group::Group;
use super::pair::Pair;
use super::side::Side;
use crate::ir::rule::SnapshotPair;
use anyhow::Result;
use rusqlite::Connection;

/// The old and the new snapshot of one comparison.
pub(crate) struct Change {
    old: Side,
    new: Side,
}

impl Change {
    /// Loads both sides of the pair of snapshots.
    pub(crate) fn load(conn: &Connection, pair: SnapshotPair) -> Result<Change> {
        Ok(Change {
            old: Side::load(conn, pair.old)?,
            new: Side::load(conn, pair.new)?,
        })
    }

    /// The old side.
    pub(crate) fn old(&self) -> &Side {
        &self.old
    }

    /// The new side.
    pub(crate) fn new(&self) -> &Side {
        &self.new
    }

    /// The old public members (see `Side::public_members`) paired with every new member at the
    /// same path.
    pub(crate) fn paired(&self) -> Vec<Pair<'_>> {
        self.old
            .public_members(&self.new)
            .into_iter()
            .flat_map(|old| {
                self.new
                    .at_path(&old.path)
                    .into_iter()
                    .map(move |new| Pair { old, new })
            })
            .collect()
    }

    /// The pairs where both sides have a group, so their kinds can be compared.
    pub(crate) fn grouped(&self) -> Vec<Pair<'_>> {
        self.paired()
            .into_iter()
            .filter(|p| p.is_grouped())
            .collect()
    }

    /// The pairs of callables: both sides in the callable group.
    pub(crate) fn callables(&self) -> Vec<Pair<'_>> {
        self.paired()
            .into_iter()
            .filter(|p| p.both_are(Group::Callable))
            .collect()
    }
}
