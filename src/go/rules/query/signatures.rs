//! Query and row reader for the return types of one snapshot.

use crate::ir::schema::{IrSignature, IrSymbol, IrType};
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Alias, Expr, ExprTrait, Query, SelectStatement};
use std::collections::HashMap;

pub(crate) fn signature_rows(
    conn: &Connection,
    snapshot: i64,
) -> Result<HashMap<i64, Option<String>>> {
    let rows = db::fetch(conn, &signature_query(snapshot), |row| {
        Ok((
            row.get::<_, i64>("symbol_id")?,
            row.get::<_, Option<String>>("returns")?,
        ))
    })?;
    Ok(rows.into_iter().collect())
}

/// Builds the query that reads the return type of every signature in a snapshot.
pub fn signature_query(snapshot: i64) -> SelectStatement {
    let mut q = Query::select();
    q.column((IrSignature::Table, IrSignature::SymbolId))
        .expr_as(
            Expr::col((IrType::Table, IrType::Text)),
            Alias::new("returns"),
        )
        .from(IrSignature::Table)
        .inner_join(
            IrSymbol::Table,
            Expr::col((IrSymbol::Table, IrSymbol::Id))
                .equals((IrSignature::Table, IrSignature::SymbolId)),
        )
        .left_join(
            IrType::Table,
            Expr::col((IrType::Table, IrType::Id))
                .equals((IrSignature::Table, IrSignature::ReturnsTypeId)),
        )
        .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(snapshot));
    q
}
