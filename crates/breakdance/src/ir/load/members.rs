use super::insert;
use super::types::insert_type;
use super::{map_modifier, map_relation};
use crate::ir::LINKED_ATTRIBUTE;
use crate::ir::schema::{IrAttribute, IrModifier, IrRelation};
use crate::model;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::Query;
use std::collections::HashMap;

pub(super) fn insert_modifiers(
    conn: &Connection,
    symbol_id: i64,
    symbol: &model::Symbol,
) -> Result<()> {
    for (position, raw) in symbol.modifiers.iter().enumerate() {
        let mut stmt = Query::insert();
        stmt.into_table(IrModifier::Table)
            .columns([
                IrModifier::SymbolId,
                IrModifier::Position,
                IrModifier::Modifier,
                IrModifier::SourceKeyword,
            ])
            .values_panic([
                symbol_id.into(),
                (position as i64).into(),
                map_modifier(raw).map(|m| m.as_str().to_string()).into(),
                raw.clone().into(),
            ]);
        insert(conn, &stmt)?;
    }
    Ok(())
}

pub(super) fn insert_relations(
    conn: &Connection,
    symbol_id: i64,
    symbol: &model::Symbol,
    by_qualified: &HashMap<&str, i64>,
) -> Result<()> {
    for (position, supertype) in symbol.supertypes.iter().enumerate() {
        let type_id = insert_type(conn, &supertype.ty, by_qualified)?;
        let mut stmt = Query::insert();
        stmt.into_table(IrRelation::Table)
            .columns([
                IrRelation::SymbolId,
                IrRelation::Position,
                IrRelation::Kind,
                IrRelation::SourceRelation,
                IrRelation::TypeId,
            ])
            .values_panic([
                symbol_id.into(),
                (position as i64).into(),
                map_relation(&supertype.relation)
                    .map(|k| k.as_str().to_string())
                    .into(),
                supertype.relation.clone().into(),
                type_id.into(),
            ]);
        insert(conn, &stmt)?;
    }
    Ok(())
}

/// Annotations (raw, in order) and the adapter's `ext` map (one attribute per key, JSON text).
pub(super) fn insert_attributes(
    conn: &Connection,
    symbol_id: i64,
    symbol: &model::Symbol,
) -> Result<()> {
    let annotations = symbol
        .annotations
        .iter()
        .map(|a| ("annotation".to_string(), a.clone()));
    let extras = symbol
        .ext
        .iter()
        .map(|(key, value)| serde_json::to_string(value).map(|text| (format!("ext.{key}"), text)))
        .collect::<Result<Vec<_>, _>>()?;
    let linked = symbol
        .location
        .as_ref()
        .filter(|location| location.linked)
        .map(|_| (LINKED_ATTRIBUTE.to_string(), "true".to_string()));
    for (key, value) in annotations.chain(extras).chain(linked) {
        let mut stmt = Query::insert();
        stmt.into_table(IrAttribute::Table)
            .columns([IrAttribute::SymbolId, IrAttribute::Key, IrAttribute::Value])
            .values_panic([symbol_id.into(), key.into(), value.into()]);
        insert(conn, &stmt)?;
    }
    Ok(())
}
