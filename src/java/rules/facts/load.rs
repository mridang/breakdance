//! Reads one snapshot of the IR into the facts the Java rules compare.

use super::sql::{signature_returns_query, symbol_ids, symbol_type_query, texts};
use super::{Side, Sym};
use crate::ir::schema::{IrModifier, IrRelation, IrType, symbols_of};
use crate::ir::vocab::Modifier;
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait, Order, Query};
use std::collections::{HashMap, HashSet};

impl Side {
    /// Reads one snapshot out of the IR tables.
    pub fn load(conn: &Connection, snapshot_id: i64) -> Result<Side> {
        let rows = symbols_of(conn, snapshot_id)?;

        let mut modifiers: HashMap<i64, HashSet<Modifier>> = HashMap::new();
        let mut q = Query::select();
        q.columns([IrModifier::SymbolId, IrModifier::Modifier])
            .from(IrModifier::Table)
            .and_where(Expr::col(IrModifier::SymbolId).in_subquery(symbol_ids(snapshot_id)));
        let found: Vec<(i64, Option<String>)> =
            db::fetch(conn, &q, |row| Ok((row.get(0)?, row.get(1)?)))?;
        for (symbol_id, word) in found {
            if let Some(modifier) = word.and_then(|w| w.parse::<Modifier>().ok()) {
                modifiers.entry(symbol_id).or_default().insert(modifier);
            }
        }

        let mut supers: HashMap<i64, Vec<String>> = HashMap::new();
        let mut q = Query::select();
        q.columns([(IrRelation::Table, IrRelation::SymbolId)])
            .columns([(IrRelation::Table, IrRelation::Position)])
            .column((IrType::Table, IrType::Text))
            .column((IrType::Table, IrType::TargetName))
            .from(IrRelation::Table)
            .inner_join(
                IrType::Table,
                Expr::col((IrType::Table, IrType::Id))
                    .equals((IrRelation::Table, IrRelation::TypeId)),
            )
            .and_where(
                Expr::col((IrRelation::Table, IrRelation::SymbolId))
                    .in_subquery(symbol_ids(snapshot_id)),
            )
            .order_by((IrRelation::Table, IrRelation::SymbolId), Order::Asc)
            .order_by((IrRelation::Table, IrRelation::Position), Order::Asc);
        let relations: Vec<(i64, String, Option<String>)> =
            db::fetch(conn, &q, |row| Ok((row.get(0)?, row.get(2)?, row.get(3)?)))?;
        for (symbol_id, text, target) in relations {
            supers
                .entry(symbol_id)
                .or_default()
                .push(target.unwrap_or(text));
        }

        let types = texts(conn, &symbol_type_query(snapshot_id))?;
        let returns = texts(conn, &signature_returns_query(snapshot_id))?;

        let mut side = Side::default();
        for (i, row) in rows.iter().enumerate() {
            let sym = Sym {
                qualified: row.qualified_name.clone(),
                name: row.name.clone(),
                kind: row.kind,
                source_kind: row.source_kind.clone(),
                visibility: row.visibility,
                parent: row.parent_name.clone(),
                modifiers: modifiers.remove(&row.id).unwrap_or_default(),
                supers: supers.remove(&row.id).unwrap_or_default(),
                type_text: types.get(&row.id).cloned(),
                returns: returns.get(&row.id).cloned(),
                value: row.value.clone(),
                file: row.file.clone(),
                line: row.line,
            };
            side.index.entry(sym.qualified.clone()).or_insert(i);
            if let Some(parent) = &sym.parent {
                side.children.entry(parent.clone()).or_default().push(i);
            }
            side.syms.push(sym);
        }

        side.public = side.public_symbols();
        side.compute_members();
        Ok(side)
    }
}
