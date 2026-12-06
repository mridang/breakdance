use crate::ir::schema::Scope;
use crate::ir::schema::idents::*;
use crate::ir::schema::rows::word_opt;
use crate::ir::schema::rows::*;
use crate::store::db;
use anyhow::{Context, Result};
use rusqlite::Connection;
use sea_query::Query;

/// The signature row of one symbol, when it has one.
pub fn signature_of(conn: &Connection, symbol_id: i64) -> Result<Option<SignatureRow>> {
    let rows = signatures_in(conn, Scope::Symbol(symbol_id))?;
    Ok(rows.into_iter().next().map(|(_, row)| row))
}

/// The signature rows of the symbols in scope, each with the id of its symbol.
pub fn signatures_in(conn: &Connection, scope: Scope) -> Result<Vec<(i64, SignatureRow)>> {
    let mut q = Query::select();
    q.columns([IrSignature::SymbolId, IrSignature::ReturnsTypeId])
        .from(IrSignature::Table)
        .and_where(scope.on(IrSignature::SymbolId));
    db::fetch(conn, &q, |row| {
        Ok((
            row.get("symbol_id")?,
            SignatureRow {
                returns_type_id: row.get("returns_type_id")?,
            },
        ))
    })
    .context("reading ir_signature")
}

/// Parameters of one symbol, in position order.
pub fn params_of(conn: &Connection, symbol_id: i64) -> Result<Vec<ParamRow>> {
    params_in(conn, Scope::Symbol(symbol_id))
}

/// Parameters of the symbols in scope, in no particular order: the reader sorts each symbol's own.
pub fn params_in(conn: &Connection, scope: Scope) -> Result<Vec<ParamRow>> {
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
    .and_where(scope.on(IrParam::SymbolId));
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

/// The exceptions the symbols in scope throw, as `(symbol id, position, type id)`, in no
/// particular order: the reader sorts each symbol's own by position.
pub fn throws_in(conn: &Connection, scope: Scope) -> Result<Vec<(i64, i64, i64)>> {
    let mut q = Query::select();
    q.columns([IrThrows::SymbolId, IrThrows::Position, IrThrows::TypeId])
        .from(IrThrows::Table)
        .and_where(scope.on(IrThrows::SymbolId));
    db::fetch(conn, &q, |row| {
        Ok((
            row.get("symbol_id")?,
            row.get("position")?,
            row.get("type_id")?,
        ))
    })
    .context("reading ir_throws")
}
