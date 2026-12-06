//! The exceptions each symbol of a snapshot declares, read from the IR.

use crate::ir::schema::{IrSymbol, IrThrows, IrType};
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Alias, Expr, ExprTrait, Order, Query, SelectStatement};
use std::collections::HashMap;

/// The exceptions every symbol of one snapshot declares, in declaration order, keyed by the
/// qualified name of the symbol. A type that the snapshot does not define is named as written.
pub(crate) fn thrown_by_symbol(
    conn: &Connection,
    snapshot: i64,
) -> Result<HashMap<String, Vec<String>>> {
    let rows = db::fetch(conn, &thrown_statement(snapshot), |row| {
        let name: Option<String> = row.get("target")?;
        let text: String = row.get("text")?;
        Ok((row.get::<_, String>("symbol")?, name.unwrap_or(text)))
    })?;
    Ok(rows
        .chunk_by(|a, b| a.0 == b.0)
        .filter_map(|group| {
            let (symbol, _) = group.first()?;
            let exceptions = group.iter().map(|(_, name)| name.clone()).collect();
            Some((symbol.clone(), exceptions))
        })
        .collect())
}

/// The query for the exceptions of every symbol in one snapshot, in symbol and position order.
fn thrown_statement(snapshot: i64) -> SelectStatement {
    Query::select()
        .expr_as(
            Expr::col((IrSymbol::Table, IrSymbol::QualifiedName)),
            Alias::new("symbol"),
        )
        .expr_as(Expr::col((IrType::Table, IrType::Text)), Alias::new("text"))
        .expr_as(
            Expr::col((IrType::Table, IrType::TargetName)),
            Alias::new("target"),
        )
        .from(IrThrows::Table)
        .inner_join(
            IrSymbol::Table,
            Expr::col((IrSymbol::Table, IrSymbol::Id))
                .equals((IrThrows::Table, IrThrows::SymbolId)),
        )
        .inner_join(
            IrType::Table,
            Expr::col((IrType::Table, IrType::Id)).equals((IrThrows::Table, IrThrows::TypeId)),
        )
        .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(snapshot))
        .order_by((IrThrows::Table, IrThrows::SymbolId), Order::Asc)
        .order_by((IrThrows::Table, IrThrows::Position), Order::Asc)
        .take()
}
