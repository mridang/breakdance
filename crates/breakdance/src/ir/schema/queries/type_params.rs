use crate::ir::schema::Scope;
use crate::ir::schema::idents::*;
use crate::ir::schema::rows::*;
use crate::store::db;
use anyhow::{Context, Result};
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait, Query, SelectStatement};

/// The statement that reads the type parameters of the symbols in scope. For one symbol it is
/// served by `ir_type_param_symbol`, which leads with the symbol and then the position.
pub(crate) fn type_params_statement(scope: Scope) -> SelectStatement {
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
    .and_where(scope.on(IrTypeParam::SymbolId));
    q.take()
}

/// Type parameters of one symbol, in position order.
pub fn type_params_of(conn: &Connection, symbol_id: i64) -> Result<Vec<TypeParamRow>> {
    type_params_in(conn, Scope::Symbol(symbol_id))
}

/// Type parameters of the symbols in scope, in no particular order: the reader sorts each
/// symbol's own by position.
pub fn type_params_in(conn: &Connection, scope: Scope) -> Result<Vec<TypeParamRow>> {
    let q = type_params_statement(scope);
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

/// The bounds of the type parameters of the symbols in scope, as `(type parameter id, position,
/// bound type id)`, in no particular order: the reader sorts each parameter's own by position.
pub fn bounds_in(conn: &Connection, scope: Scope) -> Result<Vec<(i64, i64, i64)>> {
    let owners = Query::select()
        .column(IrTypeParam::Id)
        .from(IrTypeParam::Table)
        .and_where(scope.on(IrTypeParam::SymbolId))
        .take();
    let mut q = Query::select();
    q.columns([
        IrTypeParamBound::TypeParamId,
        IrTypeParamBound::Position,
        IrTypeParamBound::TypeId,
    ])
    .from(IrTypeParamBound::Table)
    .and_where(Expr::col(IrTypeParamBound::TypeParamId).in_subquery(owners));
    db::fetch(conn, &q, |row| {
        Ok((
            row.get("type_param_id")?,
            row.get("position")?,
            row.get("type_id")?,
        ))
    })
    .context("reading ir_type_param_bound")
}
