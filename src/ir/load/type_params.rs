use super::insert;
use super::types::insert_type;
use crate::ir::schema::{IrTypeParam, IrTypeParamBound};
use crate::model;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::Query;
use std::collections::HashMap;

pub(super) fn insert_type_params(
    conn: &Connection,
    symbol_id: i64,
    symbol: &model::Symbol,
    by_qualified: &HashMap<&str, i64>,
) -> Result<()> {
    for (position, param) in symbol.type_params.iter().enumerate() {
        let default_id = match &param.default {
            Some(ty) => Some(insert_type(conn, ty, by_qualified)?),
            None => None,
        };
        let mut stmt = Query::insert();
        stmt.into_table(IrTypeParam::Table)
            .columns([
                IrTypeParam::SymbolId,
                IrTypeParam::Position,
                IrTypeParam::Name,
                IrTypeParam::Variance,
                IrTypeParam::DefaultTypeId,
            ])
            .values_panic([
                symbol_id.into(),
                (position as i64).into(),
                param.name.clone().into(),
                param.variance.clone().into(),
                default_id.into(),
            ]);
        insert(conn, &stmt)?;
        let param_id = conn.last_insert_rowid();
        for (bound_position, bound) in param.bounds.iter().enumerate() {
            let type_id = insert_type(conn, bound, by_qualified)?;
            let mut link = Query::insert();
            link.into_table(IrTypeParamBound::Table)
                .columns([
                    IrTypeParamBound::TypeParamId,
                    IrTypeParamBound::Position,
                    IrTypeParamBound::TypeId,
                ])
                .values_panic([
                    param_id.into(),
                    (bound_position as i64).into(),
                    type_id.into(),
                ]);
            insert(conn, &link)?;
        }
    }
    Ok(())
}
