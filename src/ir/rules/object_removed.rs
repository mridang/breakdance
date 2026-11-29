//! OBJECT_REMOVED: a public symbol in the old snapshot has no symbol with the same qualified name
//! in the new snapshot.

use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair, render};
use crate::ir::schema::{IrSymbol, SYMBOL_COLUMNS, SymbolRow};
use crate::ir::vocab::Visibility;
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait, Order, Query, SelectStatement};

pub struct ObjectRemoved;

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

impl Rule for ObjectRemoved {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "OBJECT_REMOVED"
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
mod tests {
    use super::*;
    use crate::ir::load::load;
    use crate::model::Snapshot;
    use sea_query::{ExplainStatement, SqliteQueryBuilder};

    const GO: &str = include_str!("../../../tests/fixtures/go/snapshots/leakdemo-go.json");
    const PYTHON: &str =
        include_str!("../../../tests/fixtures/python/snapshots/leakdemo-python.json");

    fn snapshot(text: &str) -> Snapshot {
        serde_json::from_str(text).unwrap()
    }

    /// Loads both sides into one database and runs the rule.
    fn run(old: &Snapshot, new: &Snapshot) -> Vec<Finding> {
        let mut conn = Connection::open_in_memory().unwrap();
        let old_id = load(&mut conn, old).unwrap();
        let new_id = load(&mut conn, new).unwrap();
        ObjectRemoved
            .check(
                &conn,
                SnapshotPair {
                    old: old_id,
                    new: new_id,
                },
            )
            .unwrap()
    }

    fn without(snap: &Snapshot, qualified: &str) -> Snapshot {
        let mut out = snap.clone();
        out.symbols.retain(|s| s.id != qualified);
        assert_eq!(
            out.symbols.len() + 1,
            snap.symbols.len(),
            "{qualified} not found"
        );
        out
    }

    #[test]
    fn identical_go_snapshots_give_no_findings() {
        let snap = snapshot(GO);
        assert!(run(&snap, &snap).is_empty());
    }

    #[test]
    fn identical_python_snapshots_give_no_findings() {
        let snap = snapshot(PYTHON);
        assert!(run(&snap, &snap).is_empty());
    }

    #[test]
    fn removing_a_public_go_function_gives_one_finding() {
        let old = snapshot(GO);
        let new = without(&old, "example.com/lib.NewClient");
        let findings = run(&old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].rule, "OBJECT_REMOVED");
        assert_eq!(findings[0].severity, Severity::Breaking);
        assert_eq!(findings[0].symbol, "example.com/lib.NewClient");
        assert_eq!(
            findings[0].message,
            "public Function example.com/lib.NewClient was removed"
        );
    }

    #[test]
    fn removing_a_public_python_method_gives_one_finding() {
        let old = snapshot(PYTHON);
        let new = without(&old, "demo_lib.client.Client.fetch");
        let findings = run(&old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].symbol, "demo_lib.client.Client.fetch");
    }

    #[test]
    fn removing_a_private_symbol_gives_no_finding() {
        let old = snapshot(GO);
        let private = old
            .symbols
            .iter()
            .find(|s| s.visibility == crate::model::Visibility::Private)
            .or_else(|| {
                old.symbols
                    .iter()
                    .find(|s| s.visibility == crate::model::Visibility::Internal)
            })
            .unwrap()
            .id
            .clone();
        let new = without(&old, &private);
        assert!(run(&old, &new).is_empty());
    }

    #[test]
    fn the_query_filters_on_snapshot_and_visibility_through_indexes() {
        let conn = Connection::open_in_memory().unwrap();
        crate::ir::schema::create(&conn).unwrap();
        let explain = ExplainStatement::new()
            .statement(query(SnapshotPair { old: 1, new: 2 }))
            .query_plan();
        let plan = explain.to_string(SqliteQueryBuilder);
        let mut stmt = conn.prepare(&plan).unwrap();
        let details: Vec<String> = stmt
            .query_map([], |row| row.get::<_, String>(3))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        let joined = details.join(" | ");
        assert!(!joined.contains("SCAN ir_symbol"), "full scan: {joined}");
        assert!(
            joined.contains("ir_symbol_snapshot_visibility"),
            "plan: {joined}"
        );
        assert!(
            joined.contains("ir_symbol_snapshot_qualified_name"),
            "plan: {joined}"
        );
    }
}
