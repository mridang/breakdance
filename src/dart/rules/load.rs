//! Reads one snapshot into the Dart facts: the written type texts, the snapshot's symbol subquery
//! and the side loader that fills every table of a `Side`.

use super::side::Side;
use crate::ir::schema::{IrSymbol, IrType, symbols_of};
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait, Query, SelectStatement};
use std::collections::HashMap;

/// The `ir_type` texts keyed by their ids, shared by both snapshots.
pub(super) fn type_texts(conn: &Connection) -> Result<HashMap<i64, String>> {
    let mut q = Query::select();
    q.columns([IrType::Id, IrType::Text]).from(IrType::Table);
    let rows = db::fetch(conn, &q, |row| {
        Ok((row.get::<_, i64>("id")?, row.get::<_, String>("text")?))
    })?;
    Ok(rows.into_iter().collect())
}

/// The `ir_symbol` ids of one snapshot, as a subquery.
pub(super) fn snapshot_symbol_ids(snapshot: i64) -> SelectStatement {
    let mut q = Query::select();
    q.column(IrSymbol::Id)
        .from(IrSymbol::Table)
        .and_where(Expr::col(IrSymbol::SnapshotId).eq(snapshot));
    q
}

impl Side {
    /// Reads one snapshot's symbols, callables, parameters, attributes, supertypes and modifiers.
    pub(super) fn load(
        conn: &Connection,
        snapshot: i64,
        types: &HashMap<i64, String>,
    ) -> Result<Self> {
        let rows = symbols_of(conn, snapshot)?;
        let qname: HashMap<i64, String> = rows
            .iter()
            .map(|r| (r.id, r.qualified_name.clone()))
            .collect();
        let mut side = Side::default();
        side.add_symbols(&rows, &qname);
        let callables = side.add_signatures(conn, snapshot, types, &qname)?;
        side.add_params(conn, snapshot, types, &qname)?;
        side.add_attributes(&rows, &callables, types);
        side.add_supers(conn, snapshot, types, &qname)?;
        side.add_modifiers(conn, snapshot, &qname)?;
        Ok(side)
    }
}
