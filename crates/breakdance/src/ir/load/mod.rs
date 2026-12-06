//! Converts a `model::Snapshot` into the `ir_` tables. Every mapping from a snapshot word to a
//! normalised value is a function here, returning `None` when the word has no clean target; the
//! loader then leaves the normalised column NULL and keeps the raw word beside it, so nothing is
//! invented and nothing is lost.

mod kinds;
mod members;
mod signature;
mod snapshot;
mod symbol;
mod type_params;
mod types;
mod words;

#[cfg(test)]
mod tests;

pub use kinds::{map_kind, map_origin, map_visibility, visibility_basis};
pub use words::{map_modifier, map_param_kind, map_relation, model_word};

use members::{insert_attributes, insert_modifiers, insert_relations};
use signature::insert_signature;
use snapshot::insert_snapshot;
use symbol::{insert_symbol, set_symbol_column};
use type_params::insert_type_params;
use types::insert_type;

use super::migrate;
use super::schema::{IrSymbol, IrUnresolved};
use crate::model::Snapshot;
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::Query;
use std::collections::HashMap;

fn insert(conn: &Connection, stmt: &sea_query::InsertStatement) -> Result<()> {
    db::exec(conn, stmt)?;
    Ok(())
}

/// Loads one snapshot into the `ir_` tables inside one transaction and returns its `ir_snapshot`
/// id. The same database may hold many snapshots. Pending migrations are applied first.
pub fn load(conn: &mut Connection, snapshot: &Snapshot) -> Result<i64> {
    migrate::migrate(conn)?;
    let tx = conn.transaction()?;
    let snapshot_id = insert_snapshot(&tx, snapshot)?;
    for unresolved in &snapshot.unresolved {
        let mut stmt = Query::insert();
        stmt.into_table(IrUnresolved::Table)
            .columns([
                IrUnresolved::SnapshotId,
                IrUnresolved::Symbol,
                IrUnresolved::Reason,
            ])
            .values_panic([
                snapshot_id.into(),
                unresolved.symbol.clone().into(),
                unresolved.reason.clone().into(),
            ]);
        insert(&tx, &stmt)?;
    }

    let mut ids: Vec<i64> = Vec::with_capacity(snapshot.symbols.len());
    let mut by_qualified: HashMap<&str, i64> = HashMap::new();
    for symbol in &snapshot.symbols {
        let id = insert_symbol(&tx, snapshot, snapshot_id, symbol)?;
        by_qualified.entry(symbol.id.as_str()).or_insert(id);
        ids.push(id);
    }

    for (symbol, &id) in snapshot.symbols.iter().zip(&ids) {
        if let Some(parent) = symbol.parent.as_deref().and_then(|p| by_qualified.get(p)) {
            set_symbol_column(&tx, id, IrSymbol::ParentId, *parent)?;
        }
        if let Some(ty) = &symbol.ty {
            let type_id = insert_type(&tx, ty, &by_qualified)?;
            set_symbol_column(&tx, id, IrSymbol::TypeId, type_id)?;
        }
        insert_type_params(&tx, id, symbol, &by_qualified)?;
        insert_signature(&tx, id, symbol, &by_qualified)?;
        insert_modifiers(&tx, id, symbol)?;
        insert_relations(&tx, id, symbol, &by_qualified)?;
        insert_attributes(&tx, id, symbol)?;
    }

    tx.commit()?;
    Ok(snapshot_id)
}
