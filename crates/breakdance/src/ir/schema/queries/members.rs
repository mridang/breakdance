use crate::ir::schema::Scope;
use crate::ir::schema::idents::*;
use crate::ir::schema::rows::word_opt;
use crate::ir::schema::rows::*;
use crate::store::db;
use anyhow::{Context, Result};
use rusqlite::Connection;
use sea_query::Query;

/// Modifiers of one symbol.
pub fn modifiers_of(conn: &Connection, symbol_id: i64) -> Result<Vec<ModifierRow>> {
    modifiers_in(conn, Scope::Symbol(symbol_id))
}

/// Modifiers of the symbols in scope, in no particular order: the reader sorts each symbol's own.
pub fn modifiers_in(conn: &Connection, scope: Scope) -> Result<Vec<ModifierRow>> {
    let mut q = Query::select();
    q.columns([
        IrModifier::SymbolId,
        IrModifier::Position,
        IrModifier::Modifier,
        IrModifier::SourceKeyword,
    ])
    .from(IrModifier::Table)
    .and_where(scope.on(IrModifier::SymbolId));
    db::fetch(conn, &q, |row| {
        Ok(ModifierRow {
            symbol_id: row.get("symbol_id")?,
            position: row.get("position")?,
            modifier: word_opt(row, "modifier")?,
            source_keyword: row.get("source_keyword")?,
        })
    })
    .context("reading ir_modifier")
}

/// Relations of one symbol.
pub fn relations_of(conn: &Connection, symbol_id: i64) -> Result<Vec<RelationRow>> {
    relations_in(conn, Scope::Symbol(symbol_id))
}

/// Relations of the symbols in scope, in no particular order: the reader sorts each symbol's own.
pub fn relations_in(conn: &Connection, scope: Scope) -> Result<Vec<RelationRow>> {
    let mut q = Query::select();
    q.columns([
        IrRelation::SymbolId,
        IrRelation::Position,
        IrRelation::Kind,
        IrRelation::SourceRelation,
        IrRelation::TypeId,
    ])
    .from(IrRelation::Table)
    .and_where(scope.on(IrRelation::SymbolId));
    db::fetch(conn, &q, |row| {
        Ok(RelationRow {
            symbol_id: row.get("symbol_id")?,
            position: row.get("position")?,
            kind: word_opt(row, "kind")?,
            source_relation: row.get("source_relation")?,
            type_id: row.get("type_id")?,
        })
    })
    .context("reading ir_relation")
}

/// Attributes of one symbol (annotations and the adapter's `ext` map), in insertion order.
pub fn attributes_of(conn: &Connection, symbol_id: i64) -> Result<Vec<AttributeRow>> {
    attributes_in(conn, Scope::Symbol(symbol_id))
}

/// Attributes of the symbols in scope, in no particular order: the reader sorts each symbol's own
/// by id, which is insertion order.
pub fn attributes_in(conn: &Connection, scope: Scope) -> Result<Vec<AttributeRow>> {
    let mut q = Query::select();
    q.columns([
        IrAttribute::Id,
        IrAttribute::SymbolId,
        IrAttribute::Key,
        IrAttribute::Value,
    ])
    .from(IrAttribute::Table)
    .and_where(scope.on(IrAttribute::SymbolId));
    db::fetch(conn, &q, |row| {
        Ok(AttributeRow {
            id: row.get("id")?,
            symbol_id: row.get("symbol_id")?,
            key: row.get("key")?,
            value: row.get("value")?,
        })
    })
    .context("reading ir_attribute")
}
