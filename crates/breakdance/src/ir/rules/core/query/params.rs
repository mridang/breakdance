//! Query and row reader for the parameters of one snapshot.

use crate::ir::rules::core::param::Param;
use crate::ir::schema::{IrParam, IrSymbol, IrType};
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Alias, Expr, ExprTrait, Order, Query, SelectStatement};
use std::collections::HashMap;

/// The parameter query for one snapshot: every parameter, in symbol and position order.
pub struct ParamQuery {
    snapshot: i64,
}

impl ParamQuery {
    /// Creates the query for the given snapshot.
    pub fn new(snapshot: i64) -> Self {
        Self { snapshot }
    }

    /// Reads the parameters of the snapshot, grouped by the id of the symbol they belong to.
    pub(crate) fn by_symbol(&self, conn: &Connection) -> Result<HashMap<i64, Vec<Param>>> {
        let rows = db::fetch(conn, &self.statement(), |row| {
            Ok((
                row.get::<_, i64>("symbol_id")?,
                Param::new(
                    row.get("position")?,
                    row.get("name")?,
                    row.get("type_text")?,
                )
                .with_passing(
                    row.get("optional")?,
                    row.get("source_kind")?,
                    row.get("default_text")?,
                ),
            ))
        })?;
        Ok(rows
            .chunk_by(|a, b| a.0 == b.0)
            .filter_map(|group| {
                let (symbol, _) = group.first()?;
                let params = group.iter().map(|(_, param)| param.clone()).collect();
                Some((*symbol, params))
            })
            .collect())
    }

    /// Builds the SQL that reads every parameter of the snapshot in symbol and position order.
    pub fn statement(&self) -> SelectStatement {
        Query::select()
            .column((IrParam::Table, IrParam::SymbolId))
            .column((IrParam::Table, IrParam::Position))
            .column((IrParam::Table, IrParam::Name))
            .column((IrParam::Table, IrParam::Optional))
            .column((IrParam::Table, IrParam::SourceKind))
            .column((IrParam::Table, IrParam::DefaultText))
            .expr_as(
                Expr::col((IrType::Table, IrType::Text)),
                Alias::new("type_text"),
            )
            .from(IrParam::Table)
            .inner_join(
                IrSymbol::Table,
                Expr::col((IrSymbol::Table, IrSymbol::Id))
                    .equals((IrParam::Table, IrParam::SymbolId)),
            )
            .left_join(
                IrType::Table,
                Expr::col((IrType::Table, IrType::Id)).equals((IrParam::Table, IrParam::TypeId)),
            )
            .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(self.snapshot))
            .order_by((IrParam::Table, IrParam::SymbolId), Order::Asc)
            .order_by((IrParam::Table, IrParam::Position), Order::Asc)
            .take()
    }
}
