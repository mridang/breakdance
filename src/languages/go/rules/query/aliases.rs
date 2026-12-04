//! Query for the symbols that are declared as type aliases.

use crate::ir::schema::{IrModifier, IrSymbol};
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait, Query, SelectStatement};
use std::collections::HashSet;

pub(crate) fn alias_ids(conn: &Connection, snapshot: i64) -> Result<HashSet<i64>> {
    let ids = db::fetch(conn, &alias_query(snapshot), |row| {
        row.get::<_, i64>("symbol_id")
    })?;
    Ok(ids.into_iter().collect())
}

pub(crate) fn alias_query(snapshot: i64) -> SelectStatement {
    let mut q = Query::select();
    q.column((IrModifier::Table, IrModifier::SymbolId))
        .from(IrModifier::Table)
        .inner_join(
            IrSymbol::Table,
            Expr::col((IrSymbol::Table, IrSymbol::Id))
                .equals((IrModifier::Table, IrModifier::SymbolId)),
        )
        .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(snapshot))
        .and_where(Expr::col((IrModifier::Table, IrModifier::SourceKeyword)).eq("alias"));
    q
}
