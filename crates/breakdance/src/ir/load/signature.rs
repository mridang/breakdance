use super::insert;
use super::types::insert_type;
use super::{map_param_kind, model_word};
use crate::ir::schema::{IrParam, IrSignature, IrThrows};
use crate::model;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::Query;
use std::collections::HashMap;

/// The signature: returns, throws and parameters. A callable without one writes no row.
pub(super) fn insert_signature(
    conn: &Connection,
    symbol_id: i64,
    symbol: &model::Symbol,
    by_qualified: &HashMap<&str, i64>,
) -> Result<()> {
    let Some(signature) = &symbol.signature else {
        return Ok(());
    };
    let returns_id = match &signature.returns {
        Some(ty) => Some(insert_type(conn, ty, by_qualified)?),
        None => None,
    };
    let mut stmt = Query::insert();
    stmt.into_table(IrSignature::Table)
        .columns([IrSignature::SymbolId, IrSignature::ReturnsTypeId])
        .values_panic([symbol_id.into(), returns_id.into()]);
    insert(conn, &stmt)?;

    for (position, ty) in signature.throws.iter().enumerate() {
        let type_id = insert_type(conn, ty, by_qualified)?;
        let mut stmt = Query::insert();
        stmt.into_table(IrThrows::Table)
            .columns([IrThrows::SymbolId, IrThrows::Position, IrThrows::TypeId])
            .values_panic([symbol_id.into(), (position as i64).into(), type_id.into()]);
        insert(conn, &stmt)?;
    }

    for (position, param) in signature.params.iter().enumerate() {
        let type_id = match &param.ty {
            Some(ty) => Some(insert_type(conn, ty, by_qualified)?),
            None => None,
        };
        let mut stmt = Query::insert();
        stmt.into_table(IrParam::Table)
            .columns([
                IrParam::SymbolId,
                IrParam::Position,
                IrParam::Name,
                IrParam::SourceKind,
                IrParam::ParamKind,
                IrParam::TypeId,
                IrParam::Optional,
                IrParam::DefaultText,
            ])
            .values_panic([
                symbol_id.into(),
                (position as i64).into(),
                param.name.clone().into(),
                model_word(&param.kind).into(),
                map_param_kind(param.kind)
                    .map(|k| k.as_str().to_string())
                    .into(),
                type_id.into(),
                i64::from(param.optional).into(),
                param.default.clone().into(),
            ]);
        insert(conn, &stmt)?;
    }
    Ok(())
}
