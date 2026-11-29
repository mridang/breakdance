use crate::ir::schema::idents::*;
use crate::ir::schema::rows::word;
use crate::ir::schema::rows::*;
use crate::store::db;
use anyhow::{Context, Result};
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait, Order, Query};

/// One type reference by id.
pub fn type_row(conn: &Connection, type_id: i64) -> Result<TypeRow> {
    let mut q = Query::select();
    q.columns([
        IrType::Id,
        IrType::Text,
        IrType::Origin,
        IrType::TargetName,
        IrType::TargetId,
        IrType::Nullable,
    ])
    .from(IrType::Table)
    .and_where(Expr::col(IrType::Id).eq(type_id));
    db::fetch_one(conn, &q, |row| {
        Ok(TypeRow {
            id: row.get("id")?,
            text: row.get("text")?,
            origin: word(row, "origin")?,
            target_name: row.get("target_name")?,
            target_id: row.get("target_id")?,
            nullable: row.get("nullable")?,
        })
    })
    .context("reading ir_type")?
    .with_context(|| format!("no ir_type row {type_id}"))
}

/// The argument type ids of one type reference, in position order.
pub fn type_args_of(conn: &Connection, type_id: i64) -> Result<Vec<i64>> {
    let mut q = Query::select();
    q.column(IrTypeArg::ArgId)
        .from(IrTypeArg::Table)
        .and_where(Expr::col(IrTypeArg::TypeId).eq(type_id))
        .order_by(IrTypeArg::Position, Order::Asc);
    db::fetch(conn, &q, |row| row.get(0)).context("reading ir_type_arg")
}
