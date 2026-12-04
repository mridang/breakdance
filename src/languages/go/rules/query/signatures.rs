//! Query and row reader for the return types of one snapshot.

use crate::ir::schema::{IrSignature, IrSymbol, IrType};
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Alias, Expr, ExprTrait, Query, SelectStatement};
use std::collections::HashMap;

/// The signature query for one snapshot: the return type of every signature.
pub struct SignatureQuery {
    snapshot: i64,
}

impl SignatureQuery {
    /// Creates the query for the given snapshot.
    pub fn new(snapshot: i64) -> Self {
        Self { snapshot }
    }

    /// Reads the return type of every signature in the snapshot, keyed by symbol id.
    pub(crate) fn by_symbol(&self, conn: &Connection) -> Result<HashMap<i64, Option<String>>> {
        let rows = db::fetch(conn, &self.statement(), |row| {
            Ok((
                row.get::<_, i64>("symbol_id")?,
                row.get::<_, Option<String>>("returns")?,
            ))
        })?;
        Ok(rows.into_iter().collect())
    }

    /// Builds the SQL that reads the return type of every signature in the snapshot.
    pub fn statement(&self) -> SelectStatement {
        Query::select()
            .column((IrSignature::Table, IrSignature::SymbolId))
            .expr_as(
                Expr::col((IrType::Table, IrType::Text)),
                Alias::new("returns"),
            )
            .from(IrSignature::Table)
            .inner_join(
                IrSymbol::Table,
                Expr::col((IrSymbol::Table, IrSymbol::Id))
                    .equals((IrSignature::Table, IrSignature::SymbolId)),
            )
            .left_join(
                IrType::Table,
                Expr::col((IrType::Table, IrType::Id))
                    .equals((IrSignature::Table, IrSignature::ReturnsTypeId)),
            )
            .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(self.snapshot))
            .take()
    }
}
