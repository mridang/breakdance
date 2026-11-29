//! Loads the written supertypes and the modifier words of every symbol of one snapshot.

use super::load::snapshot_symbol_ids;
use super::side::Side;
use crate::ir::schema::{IrModifier, IrRelation};
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait, Order, Query};
use std::collections::HashMap;

impl Side {
    /// Reads the written supertypes of each symbol, in declaration order.
    pub(super) fn add_supers(
        &mut self,
        conn: &Connection,
        snapshot: i64,
        types: &HashMap<i64, String>,
        qname: &HashMap<i64, String>,
    ) -> Result<()> {
        let mut relations = Query::select();
        relations
            .columns([
                IrRelation::SymbolId,
                IrRelation::Position,
                IrRelation::TypeId,
            ])
            .from(IrRelation::Table)
            .and_where(Expr::col(IrRelation::SymbolId).in_subquery(snapshot_symbol_ids(snapshot)))
            .order_by(IrRelation::SymbolId, Order::Asc)
            .order_by(IrRelation::Position, Order::Asc);
        let relation_rows = db::fetch(conn, &relations, |row| {
            Ok((
                row.get::<_, i64>("symbol_id")?,
                row.get::<_, i64>("type_id")?,
            ))
        })?;
        for (id, t) in relation_rows {
            if let (Some(q), Some(text)) = (qname.get(&id), types.get(&t)) {
                self.supers.entry(q.clone()).or_default().push(text.clone());
            }
        }
        Ok(())
    }

    /// Reads the raw modifier words of each symbol.
    pub(super) fn add_modifiers(
        &mut self,
        conn: &Connection,
        snapshot: i64,
        qname: &HashMap<i64, String>,
    ) -> Result<()> {
        let mut modifiers = Query::select();
        modifiers
            .columns([IrModifier::SymbolId, IrModifier::SourceKeyword])
            .from(IrModifier::Table)
            .and_where(Expr::col(IrModifier::SymbolId).in_subquery(snapshot_symbol_ids(snapshot)));
        let modifier_rows = db::fetch(conn, &modifiers, |row| {
            Ok((
                row.get::<_, i64>("symbol_id")?,
                row.get::<_, String>("source_keyword")?,
            ))
        })?;
        for (id, word) in modifier_rows {
            if let Some(q) = qname.get(&id) {
                self.mods.entry(q.clone()).or_default().insert(word);
            }
        }
        Ok(())
    }
}
