//! Loads the modifiers, parameters and signatures of the symbols of one snapshot.

use super::sql::under_symbol;
use super::{ordered, rows};
use crate::ir::schema::{IrModifier, IrParam};
use crate::languages::dotnet::rules::side::{Member, ParamSide};
use anyhow::Result;
use rusqlite::Connection;
use std::collections::HashMap;

/// Adds the modifier keywords of each symbol.
pub(super) fn load_modifiers(
    conn: &Connection,
    snapshot: i64,
    by_id: &mut HashMap<i64, Member>,
) -> Result<()> {
    let modifiers = rows(
        conn,
        &under_symbol(
            IrModifier::Table,
            IrModifier::SymbolId,
            &[IrModifier::SymbolId, IrModifier::SourceKeyword],
            snapshot,
        ),
        |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)),
    )?;
    for (id, word) in modifiers {
        if let Some(m) = by_id.get_mut(&id) {
            m.modifiers.insert(word);
        }
    }
    Ok(())
}

/// Adds the parameters of each callable symbol, in position order.
pub(super) fn load_params(
    conn: &Connection,
    snapshot: i64,
    types: &HashMap<i64, String>,
    by_id: &mut HashMap<i64, Member>,
) -> Result<()> {
    let params = rows(
        conn,
        &under_symbol(
            IrParam::Table,
            IrParam::SymbolId,
            &[
                IrParam::SymbolId,
                IrParam::Position,
                IrParam::Name,
                IrParam::Optional,
                IrParam::TypeId,
                IrParam::SourceKind,
                IrParam::DefaultText,
            ],
            snapshot,
        ),
        |r| {
            let side = ParamSide {
                name: r.get(2)?,
                optional: r.get::<_, i64>(3)? != 0,
                ty: r
                    .get::<_, Option<i64>>(4)?
                    .and_then(|t| types.get(&t).cloned()),
                kind: r.get(5)?,
                default: r.get(6)?,
            };
            Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, side))
        },
    )?;
    for (id, sides) in ordered(params) {
        if let Some(m) = by_id.get_mut(&id) {
            m.params = sides;
        }
    }
    Ok(())
}
