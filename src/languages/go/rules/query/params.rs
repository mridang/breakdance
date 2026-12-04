//! Query and row reader for the parameters of one snapshot.

use crate::ir::schema::{IrParam, IrSymbol, IrType};
use crate::languages::go::rules::symbol::Param;
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Alias, Expr, ExprTrait, Order, Query, SelectStatement};
use std::collections::HashMap;

pub(crate) fn param_rows(conn: &Connection, snapshot: i64) -> Result<HashMap<i64, Vec<Param>>> {
    let rows = db::fetch(conn, &param_query(snapshot), |row| {
        Ok((
            row.get::<_, i64>("symbol_id")?,
            Param {
                position: row.get("position")?,
                name: row.get("name")?,
                type_text: row.get("type_text")?,
            },
        ))
    })?;
    let mut by_symbol: HashMap<i64, Vec<Param>> = HashMap::new();
    for (symbol, param) in rows {
        by_symbol.entry(symbol).or_default().push(param);
    }
    Ok(by_symbol)
}

/// Builds the query that reads every parameter of a snapshot in symbol and position order.
pub fn param_query(snapshot: i64) -> SelectStatement {
    let mut q = Query::select();
    q.column((IrParam::Table, IrParam::SymbolId))
        .column((IrParam::Table, IrParam::Position))
        .column((IrParam::Table, IrParam::Name))
        .expr_as(
            Expr::col((IrType::Table, IrType::Text)),
            Alias::new("type_text"),
        )
        .from(IrParam::Table)
        .inner_join(
            IrSymbol::Table,
            Expr::col((IrSymbol::Table, IrSymbol::Id)).equals((IrParam::Table, IrParam::SymbolId)),
        )
        .left_join(
            IrType::Table,
            Expr::col((IrType::Table, IrType::Id)).equals((IrParam::Table, IrParam::TypeId)),
        )
        .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(snapshot))
        .order_by((IrParam::Table, IrParam::SymbolId), Order::Asc)
        .order_by((IrParam::Table, IrParam::Position), Order::Asc);
    q
}
