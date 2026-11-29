//! Rust breakage rule helpers: attribute_rows, attribute_query, relation_rows, relation_row.

use crate::ir::schema::{IrAttribute, IrSymbol};
use crate::store::db;
use anyhow::Result;
use rusqlite::{Connection, Row};
use sea_query::{Expr, ExprTrait, Query, SelectStatement};
use std::collections::HashMap;

use super::*;

/// The attributes of every symbol of the snapshot, by key.
pub(crate) fn attribute_rows(
    conn: &Connection,
    snapshot: i64,
) -> Result<HashMap<i64, HashMap<String, String>>> {
    let rows = db::fetch(conn, &attribute_query(snapshot), |row| {
        Ok((
            row.get::<_, i64>("symbol_id")?,
            (row.get::<_, String>("key")?, row.get::<_, String>("value")?),
        ))
    })?;
    let mut by_symbol: HashMap<i64, HashMap<String, String>> = HashMap::new();
    for (symbol, (key, value)) in rows {
        by_symbol.entry(symbol).or_default().insert(key, value);
    }
    Ok(by_symbol)
}

/// Selects the attribute rows of one snapshot: the `ext` values the rules read.
pub fn attribute_query(snapshot: i64) -> SelectStatement {
    let mut q = Query::select();
    q.column((IrAttribute::Table, IrAttribute::SymbolId))
        .column((IrAttribute::Table, IrAttribute::Key))
        .column((IrAttribute::Table, IrAttribute::Value))
        .from(IrAttribute::Table)
        .inner_join(
            IrSymbol::Table,
            Expr::col((IrSymbol::Table, IrSymbol::Id))
                .equals((IrAttribute::Table, IrAttribute::SymbolId)),
        )
        .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(snapshot));
    q
}

/// The relations of every symbol of the snapshot as `(relation word, written type)`, in position
/// order.
pub(crate) fn relation_rows(
    conn: &Connection,
    snapshot: i64,
) -> Result<HashMap<i64, Vec<(String, String)>>> {
    let rows = db::fetch(conn, &relation_query(snapshot), relation_row)?;
    Ok(group(rows))
}

/// Reads one relation row into its symbol id and its `(kind, written type)` pair.
pub(crate) fn relation_row(row: &Row<'_>) -> rusqlite::Result<(i64, (String, String))> {
    Ok((
        row.get("symbol_id")?,
        (
            row.get("relation")?,
            row.get::<_, Option<String>>("type_text")?
                .unwrap_or_default(),
        ),
    ))
}
