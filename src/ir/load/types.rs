use super::{insert, map_origin};
use crate::ir::schema::{IrType, IrTypeArg};
use crate::model::TypeRef;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::Query;
use std::collections::HashMap;

/// Writes one type reference, its arguments first, and returns the `ir_type` id. The target is
/// resolved against the symbols of this snapshot; a target outside it keeps only its name.
pub(super) fn insert_type(
    conn: &Connection,
    ty: &TypeRef,
    by_qualified: &HashMap<&str, i64>,
) -> Result<i64> {
    let target_id = ty
        .target
        .as_deref()
        .and_then(|t| by_qualified.get(t).copied());
    let mut stmt = Query::insert();
    stmt.into_table(IrType::Table)
        .columns([
            IrType::Text,
            IrType::Origin,
            IrType::TargetName,
            IrType::TargetId,
            IrType::Nullable,
        ])
        .values_panic([
            ty.text.clone().into(),
            map_origin(ty.origin).as_str().into(),
            ty.target.clone().into(),
            target_id.into(),
            ty.nullable.map(i64::from).into(),
        ]);
    insert(conn, &stmt)?;
    let type_id = conn.last_insert_rowid();
    for (position, arg) in ty.args.iter().enumerate() {
        let arg_id = insert_type(conn, arg, by_qualified)?;
        let mut link = Query::insert();
        link.into_table(IrTypeArg::Table)
            .columns([IrTypeArg::TypeId, IrTypeArg::Position, IrTypeArg::ArgId])
            .values_panic([type_id.into(), (position as i64).into(), arg_id.into()]);
        insert(conn, &link)?;
    }
    Ok(type_id)
}
