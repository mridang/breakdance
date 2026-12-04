//! Loads the type parameters of the generic symbols of one snapshot, with their bounds.

use super::sql::{bounds_under, under_symbol};
use super::{ordered, rows};
use crate::ir::schema::IrTypeParam;
use crate::languages::dotnet::rules::side::{Member, TypeParamSide};
use anyhow::Result;
use rusqlite::Connection;
use std::collections::HashMap;

/// Adds the type parameters of each generic symbol, with the written text of their bounds.
pub(super) fn load_type_params(
    conn: &Connection,
    snapshot: i64,
    types: &HashMap<i64, String>,
    by_id: &mut HashMap<i64, Member>,
) -> Result<()> {
    let bounds = ordered(
        rows(conn, &bounds_under(snapshot), |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
            ))
        })?
        .into_iter()
        .map(|(param, position, ty)| {
            let text = types.get(&ty).cloned().unwrap_or_default();
            (param, position, text)
        })
        .collect(),
    );

    let type_params = ordered(rows(
        conn,
        &under_symbol(
            IrTypeParam::Table,
            IrTypeParam::SymbolId,
            &[
                IrTypeParam::SymbolId,
                IrTypeParam::Position,
                IrTypeParam::Id,
                IrTypeParam::Name,
            ],
            snapshot,
        ),
        |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                (r.get::<_, i64>(2)?, r.get::<_, String>(3)?),
            ))
        },
    )?);
    for (id, params) in type_params {
        if let Some(m) = by_id.get_mut(&id) {
            m.type_params = params
                .into_iter()
                .map(|(param_id, name)| TypeParamSide {
                    name,
                    bounds: bounds.get(&param_id).cloned().unwrap_or_default(),
                })
                .collect();
        }
    }
    Ok(())
}
