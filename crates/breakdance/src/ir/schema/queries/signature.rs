use crate::ir::schema::idents::*;
use crate::ir::schema::rows::word_opt;
use crate::ir::schema::rows::*;
use crate::store::db;
use anyhow::{Context, Result};
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait, Order, Query};

/// The signature row of one symbol, when it has one.
pub fn signature_of(conn: &Connection, symbol_id: i64) -> Result<Option<SignatureRow>> {
    let mut q = Query::select();
    q.column(IrSignature::ReturnsTypeId)
        .from(IrSignature::Table)
        .and_where(Expr::col(IrSignature::SymbolId).eq(symbol_id));
    db::fetch_one(conn, &q, |row| {
        Ok(SignatureRow {
            returns_type_id: row.get(0)?,
        })
    })
    .context("reading ir_signature")
}

/// Parameters of one symbol, in position order.
pub fn params_of(conn: &Connection, symbol_id: i64) -> Result<Vec<ParamRow>> {
    let mut q = Query::select();
    q.columns([
        IrParam::SymbolId,
        IrParam::Position,
        IrParam::Name,
        IrParam::SourceKind,
        IrParam::ParamKind,
        IrParam::TypeId,
        IrParam::Optional,
        IrParam::DefaultText,
    ])
    .from(IrParam::Table)
    .and_where(Expr::col(IrParam::SymbolId).eq(symbol_id))
    .order_by(IrParam::Position, Order::Asc);
    db::fetch(conn, &q, |row| {
        Ok(ParamRow {
            symbol_id: row.get("symbol_id")?,
            position: row.get("position")?,
            name: row.get("name")?,
            source_kind: row.get("source_kind")?,
            param_kind: word_opt(row, "param_kind")?,
            type_id: row.get("type_id")?,
            optional: row.get("optional")?,
            default_text: row.get("default_text")?,
        })
    })
    .context("reading ir_param")
}

/// Type ids of the exceptions one symbol throws, in position order.
pub fn throws_of(conn: &Connection, symbol_id: i64) -> Result<Vec<i64>> {
    let mut q = Query::select();
    q.column(IrThrows::TypeId)
        .from(IrThrows::Table)
        .and_where(Expr::col(IrThrows::SymbolId).eq(symbol_id))
        .order_by(IrThrows::Position, Order::Asc);
    db::fetch(conn, &q, |row| row.get(0)).context("reading ir_throws")
}
