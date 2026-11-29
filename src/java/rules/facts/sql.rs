//! The queries that read the type texts and result types of a snapshot's symbols.

use crate::ir::schema::{IrSignature, IrSymbol, IrType};
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait, Query};
use std::collections::HashMap;

/// Reads `(id, text)` pairs and keeps the ones with a text.
pub(crate) fn texts(
    conn: &Connection,
    q: &sea_query::SelectStatement,
) -> Result<HashMap<i64, String>> {
    let rows: Vec<(i64, Option<String>)> =
        db::fetch(conn, q, |row| Ok((row.get(0)?, row.get(1)?)))?;
    Ok(rows
        .into_iter()
        .filter_map(|(id, text)| text.map(|t| (id, t)))
        .collect())
}

/// `(symbol id, type text)` for every symbol of the snapshot that has a type.
pub(crate) fn symbol_type_query(snapshot_id: i64) -> sea_query::SelectStatement {
    Query::select()
        .column((IrSymbol::Table, IrSymbol::Id))
        .column((IrType::Table, IrType::Text))
        .from(IrSymbol::Table)
        .inner_join(
            IrType::Table,
            Expr::col((IrType::Table, IrType::Id)).equals((IrSymbol::Table, IrSymbol::TypeId)),
        )
        .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(snapshot_id))
        .to_owned()
}

/// `(symbol id, result type text)` for every signature of the snapshot that has a result.
pub(crate) fn signature_returns_query(snapshot_id: i64) -> sea_query::SelectStatement {
    Query::select()
        .column((IrSignature::Table, IrSignature::SymbolId))
        .column((IrType::Table, IrType::Text))
        .from(IrSignature::Table)
        .inner_join(
            IrType::Table,
            Expr::col((IrType::Table, IrType::Id))
                .equals((IrSignature::Table, IrSignature::ReturnsTypeId)),
        )
        .and_where(Expr::col(IrSignature::SymbolId).in_subquery(symbol_ids(snapshot_id)))
        .to_owned()
}

/// `SELECT id FROM ir_symbol WHERE snapshot_id = ?`, for use as a subquery.
pub(crate) fn symbol_ids(snapshot_id: i64) -> sea_query::SelectStatement {
    Query::select()
        .column(IrSymbol::Id)
        .from(IrSymbol::Table)
        .and_where(Expr::col(IrSymbol::SnapshotId).eq(snapshot_id))
        .to_owned()
}
