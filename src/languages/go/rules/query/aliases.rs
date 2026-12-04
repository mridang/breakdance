//! Query for the symbols that are declared as type aliases.

use crate::ir::schema::{IrModifier, IrSymbol};
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait, Query, SelectStatement};
use std::collections::HashSet;

/// The alias query for one snapshot: which of its symbols are declared as type aliases.
pub(crate) struct AliasQuery {
    snapshot: i64,
}

impl AliasQuery {
    /// Creates the query for the given snapshot.
    pub(crate) fn new(snapshot: i64) -> Self {
        Self { snapshot }
    }

    /// Reads the ids of every symbol in the snapshot that is declared as a type alias.
    pub(crate) fn symbol_ids(&self, conn: &Connection) -> Result<HashSet<i64>> {
        let ids = db::fetch(conn, &self.statement(), |row| {
            row.get::<_, i64>("symbol_id")
        })?;
        Ok(ids.into_iter().collect())
    }

    /// Builds the SQL that selects the ids of the alias modifiers of the snapshot's symbols.
    pub(crate) fn statement(&self) -> SelectStatement {
        Query::select()
            .column((IrModifier::Table, IrModifier::SymbolId))
            .from(IrModifier::Table)
            .inner_join(
                IrSymbol::Table,
                Expr::col((IrSymbol::Table, IrSymbol::Id))
                    .equals((IrModifier::Table, IrModifier::SymbolId)),
            )
            .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(self.snapshot))
            .and_where(Expr::col((IrModifier::Table, IrModifier::SourceKeyword)).eq("alias"))
            .take()
    }
}
