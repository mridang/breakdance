//! Loads the supertype relations and the property setter visibility of the symbols of one snapshot.

use super::rows;
use super::sql::under_symbol;
use crate::ir::schema::{IrAttribute, IrRelation, IrSignature};
use crate::languages::dotnet::rules::side::Member;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait};
use serde_json::Value;
use std::collections::HashMap;

/// Adds the supertype relations (`extends`, `implements`) of each symbol, as text pairs.
pub(super) fn load_relations(
    conn: &Connection,
    snapshot: i64,
    types: &HashMap<i64, String>,
    by_id: &mut HashMap<i64, Member>,
) -> Result<()> {
    let relations = rows(
        conn,
        &under_symbol(
            IrRelation::Table,
            IrRelation::SymbolId,
            &[
                IrRelation::SymbolId,
                IrRelation::SourceRelation,
                IrRelation::TypeId,
            ],
            snapshot,
        ),
        |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
            ))
        },
    )?;
    for (id, relation, ty) in relations {
        if let Some(m) = by_id.get_mut(&id) {
            let text = types.get(&ty).cloned().unwrap_or_default();
            m.supertypes.insert((relation, text));
        }
    }
    Ok(())
}

/// Sets the setter visibility of each property from its `ext.setter` attribute. The adapter stores
/// the accessor visibility as a JSON string, or null when the setter is absent.
pub(super) fn load_setters(
    conn: &Connection,
    snapshot: i64,
    by_id: &mut HashMap<i64, Member>,
) -> Result<()> {
    let mut setter_query = under_symbol(
        IrAttribute::Table,
        IrAttribute::SymbolId,
        &[IrAttribute::SymbolId, IrAttribute::Value],
        snapshot,
    );
    setter_query.and_where(Expr::col((IrAttribute::Table, IrAttribute::Key)).eq("ext.setter"));
    for (id, value) in rows(conn, &setter_query, |r| {
        Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
    })? {
        if let Some(m) = by_id.get_mut(&id) {
            m.setter = serde_json::from_str::<Value>(&value)
                .ok()
                .and_then(|v| v.as_str().map(str::to_owned));
        }
    }
    Ok(())
}

/// Adds the return type of each symbol that has a signature.
pub(super) fn load_signatures(
    conn: &Connection,
    snapshot: i64,
    types: &HashMap<i64, String>,
    by_id: &mut HashMap<i64, Member>,
) -> Result<()> {
    let signatures = rows(
        conn,
        &under_symbol(
            IrSignature::Table,
            IrSignature::SymbolId,
            &[IrSignature::SymbolId, IrSignature::ReturnsTypeId],
            snapshot,
        ),
        |r| Ok((r.get::<_, i64>(0)?, r.get::<_, Option<i64>>(1)?)),
    )?;
    for (id, returns) in signatures {
        if let Some(m) = by_id.get_mut(&id) {
            m.signature = Some(returns.and_then(|t| types.get(&t).cloned()));
        }
    }
    Ok(())
}
