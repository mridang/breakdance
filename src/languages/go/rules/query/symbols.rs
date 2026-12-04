//! Query and row reader for the symbols of one snapshot.

use super::symbol_row::SymbolRow;
use crate::ir::schema::{IrSymbol, IrType};
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Alias, Expr, ExprTrait, Order, Query, SelectStatement};

pub(crate) fn symbol_rows(conn: &Connection, snapshot: i64) -> Result<Vec<SymbolRow>> {
    Ok(db::fetch(
        conn,
        &symbol_query(snapshot),
        SymbolRow::from_row,
    )?)
}

/// Builds the query that reads every symbol of a snapshot in id order, with its type text.
pub fn symbol_query(snapshot: i64) -> SelectStatement {
    let mut q = Query::select();
    q.column((IrSymbol::Table, IrSymbol::Id))
        .column((IrSymbol::Table, IrSymbol::Name))
        .column((IrSymbol::Table, IrSymbol::QualifiedName))
        .column((IrSymbol::Table, IrSymbol::Kind))
        .column((IrSymbol::Table, IrSymbol::SourceKind))
        .column((IrSymbol::Table, IrSymbol::Visibility))
        .column((IrSymbol::Table, IrSymbol::ParentId))
        .column((IrSymbol::Table, IrSymbol::ParentName))
        .column((IrSymbol::Table, IrSymbol::Value))
        .column((IrSymbol::Table, IrSymbol::File))
        .column((IrSymbol::Table, IrSymbol::Line))
        .expr_as(
            Expr::col((IrType::Table, IrType::Text)),
            Alias::new("type_text"),
        )
        .from(IrSymbol::Table)
        .left_join(
            IrType::Table,
            Expr::col((IrType::Table, IrType::Id)).equals((IrSymbol::Table, IrSymbol::TypeId)),
        )
        .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(snapshot))
        .order_by((IrSymbol::Table, IrSymbol::Id), Order::Asc);
    q
}
