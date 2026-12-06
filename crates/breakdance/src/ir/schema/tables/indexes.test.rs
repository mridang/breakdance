//! Unit tests for `indexes`, kept beside the code they check.

use crate::ir::schema::{create, type_params_statement};
use rusqlite::Connection;
use sea_query::SqliteQueryBuilder;

/// The plan details SQLite gives for a statement, on a freshly created schema.
fn plan(sql: &str) -> String {
    let conn = Connection::open_in_memory().unwrap();
    create(&conn).unwrap();
    let mut stmt = conn.prepare(&format!("EXPLAIN QUERY PLAN {sql}")).unwrap();
    let details = stmt.query_map([], |row| row.get::<_, String>(3)).unwrap();
    details.map(Result::unwrap).collect::<Vec<_>>().join("\n")
}

#[test]
fn type_params_of_a_symbol_is_served_by_its_index() {
    let sql = type_params_statement(7).to_string(SqliteQueryBuilder);
    let detail = plan(&sql);
    assert!(detail.contains("ir_type_param_symbol"), "{detail}");
}

#[test]
fn type_params_of_a_symbol_does_not_scan_the_table() {
    let sql = type_params_statement(7).to_string(SqliteQueryBuilder);
    let detail = plan(&sql);
    assert!(!detail.contains("SCAN ir_type_param"), "{detail}");
}

#[test]
fn type_params_of_a_symbol_needs_no_temporary_sort() {
    let sql = type_params_statement(7).to_string(SqliteQueryBuilder);
    let detail = plan(&sql);
    assert!(!detail.contains("TEMP B-TREE"), "{detail}");
}
