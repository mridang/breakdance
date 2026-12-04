//! The attribute values of one snapshot's symbols.

use crate::ir::schema::{IrAttribute, IrSymbol};
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait, Query, SelectStatement};

use super::RowsBySymbol;

/// Reads the `ext` attribute values of every symbol of one snapshot.
pub struct AttributeQuery;

impl AttributeQuery {
    /// The `(key, value)` attributes of every symbol of the snapshot, keyed by symbol id.
    pub fn fetch(conn: &Connection, snapshot: i64) -> Result<RowsBySymbol<(String, String)>> {
        let rows = db::fetch(conn, &Self::for_snapshot(snapshot), |row| {
            Ok((
                row.get::<_, i64>("symbol_id")?,
                (row.get::<_, String>("key")?, row.get::<_, String>("value")?),
            ))
        })?;
        Ok(RowsBySymbol::new(rows))
    }

    /// Selects the attribute rows of one snapshot: the `ext` values the rules read.
    pub fn for_snapshot(snapshot: i64) -> SelectStatement {
        Query::select()
            .column((IrAttribute::Table, IrAttribute::SymbolId))
            .column((IrAttribute::Table, IrAttribute::Key))
            .column((IrAttribute::Table, IrAttribute::Value))
            .from(IrAttribute::Table)
            .inner_join(
                IrSymbol::Table,
                Expr::col((IrSymbol::Table, IrSymbol::Id))
                    .equals((IrAttribute::Table, IrAttribute::SymbolId)),
            )
            .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(snapshot))
            .take()
    }
}
