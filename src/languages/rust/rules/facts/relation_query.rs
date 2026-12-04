//! The supertype and trait-impl relations of one snapshot's symbols.

use crate::ir::schema::{IrRelation, IrSymbol, IrType};
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Alias, Expr, ExprTrait, Order, Query, SelectStatement};

use super::RowsBySymbol;

/// Reads the relations of every symbol of one snapshot.
pub struct RelationQuery;

impl RelationQuery {
    /// The `(relation word, written type)` pairs of every symbol of the snapshot, keyed by symbol
    /// id, in position order.
    pub fn fetch(conn: &Connection, snapshot: i64) -> Result<RowsBySymbol<(String, String)>> {
        let rows = db::fetch(conn, &Self::for_snapshot(snapshot), |row| {
            Ok((
                row.get::<_, i64>("symbol_id")?,
                (
                    row.get::<_, String>("relation")?,
                    row.get::<_, Option<String>>("type_text")?
                        .unwrap_or_default(),
                ),
            ))
        })?;
        Ok(RowsBySymbol::new(rows))
    }

    /// Selects the relation rows of one snapshot: the supertypes and trait impls the rules compare.
    pub fn for_snapshot(snapshot: i64) -> SelectStatement {
        Query::select()
            .column((IrRelation::Table, IrRelation::SymbolId))
            .expr_as(
                Expr::col((IrRelation::Table, IrRelation::SourceRelation)),
                Alias::new("relation"),
            )
            .expr_as(
                Expr::col((IrType::Table, IrType::Text)),
                Alias::new("type_text"),
            )
            .from(IrRelation::Table)
            .inner_join(
                IrSymbol::Table,
                Expr::col((IrSymbol::Table, IrSymbol::Id))
                    .equals((IrRelation::Table, IrRelation::SymbolId)),
            )
            .left_join(
                IrType::Table,
                Expr::col((IrType::Table, IrType::Id))
                    .equals((IrRelation::Table, IrRelation::TypeId)),
            )
            .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(snapshot))
            .order_by((IrRelation::Table, IrRelation::SymbolId), Order::Asc)
            .order_by((IrRelation::Table, IrRelation::Position), Order::Asc)
            .take()
    }
}
