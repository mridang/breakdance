//! Query and row reader for the symbols of one snapshot.

use super::symbol_row::SymbolRow;
use crate::ir::schema::{IrSymbol, IrType};
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Alias, Expr, ExprTrait, Order, Query, SelectStatement};

/// The symbol query for one snapshot: every symbol with its type text, in id order.
pub struct SymbolQuery {
    snapshot: i64,
}

impl SymbolQuery {
    /// Creates the query for the given snapshot.
    pub fn new(snapshot: i64) -> Self {
        Self { snapshot }
    }

    /// Reads every symbol row of the snapshot.
    pub(crate) fn rows(&self, conn: &Connection) -> Result<Vec<SymbolRow>> {
        Ok(db::fetch(conn, &self.statement(), SymbolRow::from_row)?)
    }

    /// Builds the SQL that reads every symbol of the snapshot in id order, with its type text.
    pub fn statement(&self) -> SelectStatement {
        Query::select()
            .column((IrSymbol::Table, IrSymbol::Id))
            .column((IrSymbol::Table, IrSymbol::Name))
            .column((IrSymbol::Table, IrSymbol::QualifiedName))
            .column((IrSymbol::Table, IrSymbol::Kind))
            .column((IrSymbol::Table, IrSymbol::SourceKind))
            .column((IrSymbol::Table, IrSymbol::Visibility))
            .column((IrSymbol::Table, IrSymbol::Internal))
            .column((IrSymbol::Table, IrSymbol::Deprecated))
            .column((IrSymbol::Table, IrSymbol::ParentId))
            .column((IrSymbol::Table, IrSymbol::ParentName))
            .column((IrSymbol::Table, IrSymbol::Value))
            .column((IrSymbol::Table, IrSymbol::File))
            .column((IrSymbol::Table, IrSymbol::Line))
            .expr_as(
                Expr::col((IrType::Table, IrType::Text)),
                Alias::new("type_text"),
            )
            .from(IrSymbol::Table)
            .left_join(
                IrType::Table,
                Expr::col((IrType::Table, IrType::Id)).equals((IrSymbol::Table, IrSymbol::TypeId)),
            )
            .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(self.snapshot))
            .order_by((IrSymbol::Table, IrSymbol::Id), Order::Asc)
            .take()
    }
}
