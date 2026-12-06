//! Unit tests for `indexes`, kept beside the code they check.

use crate::ir::schema::{Scope, create, type_params_statement};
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

/// The plan of the type parameters of one symbol.
fn one_symbol_plan() -> String {
    plan(&type_params_statement(Scope::Symbol(7)).to_string(SqliteQueryBuilder))
}

/// The plan of the type parameters of every symbol of a snapshot.
fn snapshot_plan() -> String {
    plan(&type_params_statement(Scope::Snapshot(1)).to_string(SqliteQueryBuilder))
}

#[test]
fn type_params_of_a_symbol_is_served_by_its_index() {
    assert!(one_symbol_plan().contains("ir_type_param_symbol"));
}

#[test]
fn type_params_of_a_symbol_does_not_scan_the_table() {
    assert!(!one_symbol_plan().contains("SCAN ir_type_param"));
}

#[test]
fn type_params_of_a_symbol_needs_no_temporary_sort() {
    assert!(!one_symbol_plan().contains("TEMP B-TREE"));
}

#[test]
fn type_params_of_a_snapshot_are_found_through_its_symbols_without_a_scan() {
    let detail = snapshot_plan();
    assert!(detail.contains("ir_type_param_symbol"), "{detail}");
    assert!(!detail.contains("SCAN ir_type_param"), "{detail}");
}
