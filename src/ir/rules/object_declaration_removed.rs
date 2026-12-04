//! OBJECT_DECLARATION_REMOVED: a public symbol in the old snapshot has no symbol with the same qualified name
//! in the new snapshot.

use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair, render};
use crate::ir::schema::{IrSymbol, SYMBOL_COLUMNS, SymbolRow};
use crate::ir::vocab::Visibility;
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait, Order, Query, SelectStatement};

pub struct ObjectDeclarationRemoved;

const MESSAGE: &str = "public {kind} {symbol} was removed";

/// The query behind the rule. Public symbols of the old snapshot whose qualified name does not
/// appear in the new one.
pub fn query(pair: SnapshotPair) -> SelectStatement {
    let mut still_there = Query::select();
    still_there
        .column(IrSymbol::QualifiedName)
        .from(IrSymbol::Table)
        .and_where(Expr::col(IrSymbol::SnapshotId).eq(pair.new));

    let mut removed = Query::select();
    removed
        .columns(SYMBOL_COLUMNS)
        .from(IrSymbol::Table)
        .and_where(Expr::col(IrSymbol::SnapshotId).eq(pair.old))
        .and_where(Expr::col(IrSymbol::Visibility).eq(Visibility::Public.as_str()))
        .and_where(Expr::col(IrSymbol::QualifiedName).not_in_subquery(still_there))
        .order_by(IrSymbol::Id, Order::Asc);
    removed
}

impl Rule for ObjectDeclarationRemoved {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Removed
    }

    fn id(&self) -> &'static str {
        "OBJECT_DECLARATION_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        MESSAGE
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let rows = db::fetch(conn, &query(pair), SymbolRow::from_row)?;
        Ok(rows
            .into_iter()
            .map(|row| {
                let kind = row
                    .kind
                    .map(|k| k.as_str().to_string())
                    .unwrap_or_else(|| row.source_kind.clone());
                Finding {
                    rule: self.id(),
                    severity: self.severity(),
                    message: render(
                        self.message(),
                        &[("kind", &kind), ("symbol", &row.qualified_name)],
                    ),
                    symbol: row.qualified_name,
                    file: row.file,
                    line: row.line,
                }
            })
            .collect())
    }
}

#[cfg(test)]
mod tests;
