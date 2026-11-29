//! One snapshot loaded for the rules: every symbol, with indexes by id, path and qualified name.

use super::member::Member;
use crate::ir::schema;
use anyhow::Result;
use rusqlite::Connection;
use std::collections::HashMap;

/// One snapshot loaded for the rules: every symbol, with indexes by id, path and qualified name.
pub(crate) struct Side {
    pub(crate) members: Vec<Member>,
    pub(crate) by_id: HashMap<i64, usize>,
    pub(crate) by_path: HashMap<String, Vec<usize>>,
    pub(crate) by_qualified: HashMap<String, Vec<usize>>,
}

impl Side {
    /// Loads every symbol of the snapshot and builds the three indexes over them.
    pub(crate) fn load(conn: &Connection, snapshot_id: i64) -> Result<Side> {
        let mut members = Vec::new();
        for row in schema::symbols_of(conn, snapshot_id)? {
            members.push(Member::load(conn, row)?);
        }
        let mut side = Side {
            members: Vec::new(),
            by_id: HashMap::new(),
            by_path: HashMap::new(),
            by_qualified: HashMap::new(),
        };
        for (index, member) in members.iter().enumerate() {
            side.by_id.insert(member.row.id, index);
            side.by_path
                .entry(member.path.clone())
                .or_default()
                .push(index);
            side.by_qualified
                .entry(member.row.qualified_name.clone())
                .or_default()
                .push(index);
        }
        side.members = members;
        Ok(side)
    }
}
