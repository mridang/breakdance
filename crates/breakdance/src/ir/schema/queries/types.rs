use crate::ir::schema::idents::*;
use crate::ir::schema::rows::word;
use crate::ir::schema::rows::*;
use crate::store::db;
use anyhow::{Context, Result};
use rusqlite::{Connection, Row};
use sea_query::{Expr, ExprTrait, Query};

/// The columns of one `ir_type` row, in the order `type_row_of` reads them.
fn type_columns() -> [IrType; 6] {
    [
        IrType::Id,
        IrType::Text,
        IrType::Origin,
        IrType::TargetName,
        IrType::TargetId,
        IrType::Nullable,
    ]
}

/// Reads one `ir_type` row selected with `type_columns`.
fn type_row_of(row: &Row<'_>) -> rusqlite::Result<TypeRow> {
    Ok(TypeRow {
        id: row.get("id")?,
        text: row.get("text")?,
        origin: word(row, "origin")?,
        target_name: row.get("target_name")?,
        target_id: row.get("target_id")?,
        nullable: row.get("nullable")?,
    })
}

/// One type reference by id.
pub fn type_row(conn: &Connection, type_id: i64) -> Result<TypeRow> {
    let mut q = Query::select();
    q.columns(type_columns())
        .from(IrType::Table)
        .and_where(Expr::col(IrType::Id).eq(type_id));
    db::fetch_one(conn, &q, type_row_of)
        .context("reading ir_type")?
        .with_context(|| format!("no ir_type row {type_id}"))
}

/// Every type reference in the database, in no particular order. Type rows carry no snapshot, so
/// a snapshot's type references are looked up among all of them, once.
pub fn types_all(conn: &Connection) -> Result<Vec<TypeRow>> {
    let mut q = Query::select();
    q.columns(type_columns()).from(IrType::Table);
    db::fetch(conn, &q, type_row_of).context("reading ir_type")
}

/// Every argument link in the database as `(type id, position, argument type id)`, in no
/// particular order: the reader sorts each type's own by position.
pub fn type_args_all(conn: &Connection) -> Result<Vec<(i64, i64, i64)>> {
    let mut q = Query::select();
    q.columns([IrTypeArg::TypeId, IrTypeArg::Position, IrTypeArg::ArgId])
        .from(IrTypeArg::Table);
    db::fetch(conn, &q, |row| {
        Ok((
            row.get("type_id")?,
            row.get("position")?,
            row.get("arg_id")?,
        ))
    })
    .context("reading ir_type_arg")
}
