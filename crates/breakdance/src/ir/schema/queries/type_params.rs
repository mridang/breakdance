use crate::ir::schema::idents::*;
use crate::ir::schema::rows::*;
use crate::store::db;
use anyhow::{Context, Result};
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait, Order, Query, SelectStatement};

/// The statement `type_params_of` sends: the type parameters of one symbol, in position order.
/// Served by `ir_type_param_symbol`, which leads with the symbol and then the position.
pub(crate) fn type_params_statement(symbol_id: i64) -> SelectStatement {
    let mut q = Query::select();
    q.columns([
        IrTypeParam::Id,
        IrTypeParam::SymbolId,
        IrTypeParam::Position,
        IrTypeParam::Name,
        IrTypeParam::Variance,
        IrTypeParam::DefaultTypeId,
    ])
    .from(IrTypeParam::Table)
    .and_where(Expr::col(IrTypeParam::SymbolId).eq(symbol_id))
    .order_by(IrTypeParam::Position, Order::Asc);
    q.take()
}

/// Type parameters of one symbol, in position order.
pub fn type_params_of(conn: &Connection, symbol_id: i64) -> Result<Vec<TypeParamRow>> {
    let q = type_params_statement(symbol_id);
    db::fetch(conn, &q, |row| {
        Ok(TypeParamRow {
            id: row.get("id")?,
            symbol_id: row.get("symbol_id")?,
            position: row.get("position")?,
            name: row.get("name")?,
            variance: row.get("variance")?,
            default_type_id: row.get("default_type_id")?,
        })
    })
    .context("reading ir_type_param")
}

/// Bound type ids of one type parameter, in position order.
pub fn bounds_of(conn: &Connection, type_param_id: i64) -> Result<Vec<i64>> {
    let mut q = Query::select();
    q.column(IrTypeParamBound::TypeId)
        .from(IrTypeParamBound::Table)
        .and_where(Expr::col(IrTypeParamBound::TypeParamId).eq(type_param_id))
        .order_by(IrTypeParamBound::Position, Order::Asc);
    db::fetch(conn, &q, |row| row.get(0)).context("reading ir_type_param_bound")
}
