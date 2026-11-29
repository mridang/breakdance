use crate::ir::schema::idents::*;
use crate::ir::schema::rows::*;
use crate::store::db;
use anyhow::{Context, Result};
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait, Order, Query};

/// Every symbol of a snapshot, in insertion order.
pub fn symbols_of(conn: &Connection, snapshot_id: i64) -> Result<Vec<SymbolRow>> {
    let mut q = Query::select();
    q.columns(SYMBOL_COLUMNS)
        .from(IrSymbol::Table)
        .and_where(Expr::col(IrSymbol::SnapshotId).eq(snapshot_id))
        .order_by(IrSymbol::Id, Order::Asc);
    db::fetch(conn, &q, SymbolRow::from_row).context("reading ir_symbol")
}

/// The snapshot header row.
pub fn snapshot(conn: &Connection, snapshot_id: i64) -> Result<Option<SnapshotRow>> {
    let mut q = Query::select();
    q.columns([
        IrSnapshot::Id,
        IrSnapshot::Language,
        IrSnapshot::Package,
        IrSnapshot::Tool,
        IrSnapshot::ToolVersion,
        IrSnapshot::FormatVersion,
        IrSnapshot::SchemaVersion,
    ])
    .from(IrSnapshot::Table)
    .and_where(Expr::col(IrSnapshot::Id).eq(snapshot_id));
    db::fetch_one(conn, &q, |row| {
        Ok(SnapshotRow {
            id: row.get("id")?,
            language: row.get("language")?,
            package: row.get("package")?,
            tool: row.get("tool")?,
            tool_version: row.get("tool_version")?,
            format_version: row.get("format_version")?,
            schema_version: row.get("schema_version")?,
        })
    })
    .context("reading ir_snapshot")
}

/// The unresolved entries of a snapshot, in insertion order.
pub fn unresolved_of(conn: &Connection, snapshot_id: i64) -> Result<Vec<UnresolvedRow>> {
    let mut q = Query::select();
    q.columns([
        IrUnresolved::Id,
        IrUnresolved::SnapshotId,
        IrUnresolved::Symbol,
        IrUnresolved::Reason,
    ])
    .from(IrUnresolved::Table)
    .and_where(Expr::col(IrUnresolved::SnapshotId).eq(snapshot_id))
    .order_by(IrUnresolved::Id, Order::Asc);
    db::fetch(conn, &q, |row| {
        Ok(UnresolvedRow {
            id: row.get("id")?,
            snapshot_id: row.get("snapshot_id")?,
            symbol: row.get("symbol")?,
            reason: row.get("reason")?,
        })
    })
    .context("reading ir_unresolved")
}
