//! The modifier words of one snapshot's symbols.

use crate::ir::schema::{IrModifier, IrSymbol};
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Alias, Expr, ExprTrait, Order, Query, SelectStatement};

use super::RowsBySymbol;

/// Reads the modifier words of every symbol of one snapshot.
pub struct ModifierQuery;

impl ModifierQuery {
    /// The modifier words of every symbol of the snapshot, keyed by symbol id, in position order.
    pub fn fetch(conn: &Connection, snapshot: i64) -> Result<RowsBySymbol<String>> {
        let rows = db::fetch(conn, &Self::for_snapshot(snapshot), |row| {
            Ok((
                row.get::<_, i64>("symbol_id")?,
                row.get::<_, Option<String>>("word")?,
            ))
        })?;
        Ok(RowsBySymbol::new(
            rows.into_iter()
                .filter_map(|(id, word)| word.map(|w| (id, w)))
                .collect(),
        ))
    }

    /// The raw modifier words of every symbol of the snapshot, in position order.
    pub fn for_snapshot(snapshot: i64) -> SelectStatement {
        Query::select()
            .column((IrModifier::Table, IrModifier::SymbolId))
            .expr_as(
                Expr::col((IrModifier::Table, IrModifier::SourceKeyword)),
                Alias::new("word"),
            )
            .from(IrModifier::Table)
            .inner_join(
                IrSymbol::Table,
                Expr::col((IrSymbol::Table, IrSymbol::Id))
                    .equals((IrModifier::Table, IrModifier::SymbolId)),
            )
            .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(snapshot))
            .order_by((IrModifier::Table, IrModifier::SymbolId), Order::Asc)
            .order_by((IrModifier::Table, IrModifier::Position), Order::Asc)
            .take()
    }
}
