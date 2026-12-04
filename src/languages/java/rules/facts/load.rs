//! Reads one snapshot of the IR into the facts the Java rules compare.

use super::groups::Groups;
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
        let modifiers = Side::modifiers_of(conn, snapshot_id)?;
        let supers = Side::supertypes_of(conn, snapshot_id)?;
        let types = texts(conn, &symbol_type_query(snapshot_id))?;
        let returns = texts(conn, &signature_returns_query(snapshot_id))?;

        let syms: Vec<Sym> = rows
            .iter()
            .map(|row| Sym {
                qualified: row.qualified_name.clone(),
                name: row.name.clone(),
                kind: row.kind,
                source_kind: row.source_kind.clone(),
                visibility: row.visibility,
                parent: row.parent_name.clone(),
                modifiers: modifiers
                    .get(&row.id)
                    .map(|found| found.iter().cloned().collect())
                    .unwrap_or_default(),
                supers: supers.get(&row.id).cloned().unwrap_or_default(),
                type_text: types.get(&row.id).cloned(),
                returns: returns.get(&row.id).cloned(),
                value: row.value.clone(),
                file: row.file.clone(),
                line: row.line,
            })
            .collect();
        Ok(Side::from_symbols(syms))
    }

    /// The modifiers of each symbol of the snapshot, for the words the IR knows.
    fn modifiers_of(conn: &Connection, snapshot_id: i64) -> Result<HashMap<i64, Vec<Modifier>>> {
        let q = Query::select()
            .columns([IrModifier::SymbolId, IrModifier::Modifier])
            .from(IrModifier::Table)
            .and_where(Expr::col(IrModifier::SymbolId).in_subquery(symbol_ids(snapshot_id)))
            .to_owned();
        let found: Vec<(i64, Option<String>)> =
            db::fetch(conn, &q, |row| Ok((row.get(0)?, row.get(1)?)))?;
        Ok(
            Groups::of(found.into_iter().filter_map(|(symbol_id, word)| {
                word.and_then(|w| w.parse::<Modifier>().ok())
                    .map(|modifier| (symbol_id, modifier))
            }))
            .into_map(),
        )
    }

    /// The supertypes of each symbol of the snapshot, in source order.
    fn supertypes_of(conn: &Connection, snapshot_id: i64) -> Result<HashMap<i64, Vec<String>>> {
        let q = Query::select()
            .columns([(IrRelation::Table, IrRelation::SymbolId)])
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
            .order_by((IrRelation::Table, IrRelation::Position), Order::Asc)
            .to_owned();
        let relations: Vec<(i64, String, Option<String>)> =
            db::fetch(conn, &q, |row| Ok((row.get(0)?, row.get(2)?, row.get(3)?)))?;
        let named = relations
            .into_iter()
            .map(|(symbol_id, text, target)| (symbol_id, target.unwrap_or(text)));
        Ok(Groups::of(named).into_map())
    }

    /// Builds a side from its symbols, deriving the index, the public set and the members.
    fn from_symbols(syms: Vec<Sym>) -> Side {
        let index = syms
            .iter()
            .enumerate()
            .rev()
            .map(|(i, sym)| (sym.qualified.clone(), i))
            .collect();
        let children = Groups::of(
            syms.iter()
                .enumerate()
                .filter_map(|(i, sym)| sym.parent.clone().map(|parent| (parent, i))),
        )
        .into_map();
        let base = Side {
            syms,
            index,
            children,
            public: HashSet::new(),
            members: HashMap::new(),
            declared: HashMap::new(),
        };
        let public = base.public_symbols();
        let members = base.compute_members();
        let declared = Groups::of(members.iter().flat_map(|(container, list)| {
            list.iter()
                .map(move |member| ((container.clone(), member.sig.clone()), member.id.clone()))
        }))
        .into_map();
        Side {
            public,
            members,
            declared,
            ..base
        }
    }
}
