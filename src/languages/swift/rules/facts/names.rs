//! The qualified names of every symbol of one snapshot, public or not.

use crate::ir::schema::IrSymbol;
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait, Query};
use std::collections::HashSet;

/// The names a snapshot declares, so a rule can tell a symbol that is new from one that existed.
pub struct Names(HashSet<String>);

impl Names {
    /// Reads the qualified names of every symbol of a snapshot.
    pub fn load(conn: &Connection, snapshot_id: i64) -> Result<Names> {
        let query = Query::select()
            .column(IrSymbol::QualifiedName)
            .from(IrSymbol::Table)
            .and_where(Expr::col(IrSymbol::SnapshotId).eq(snapshot_id))
            .to_owned();
        let names = db::fetch(conn, &query, |row| row.get::<_, String>(0))?;
        Ok(Names(names.into_iter().collect()))
    }

    /// Whether the snapshot declares a symbol with this qualified name.
    pub fn contains(&self, name: &str) -> bool {
        self.0.contains(name)
    }
}
